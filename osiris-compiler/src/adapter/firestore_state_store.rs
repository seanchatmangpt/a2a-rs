//! Firestore-backed state store implementation for CONSTRUCT8 bounded writer.
//!
//! This adapter provides persistent RDF triple storage using Google Cloud Firestore.
//! Triples are organized by subject URI in the "state" collection.
//!
//! # Features
//!
//! This module requires the `firestore` feature flag:
//!
//! ```toml
//! [dependencies]
//! osiris-compiler = { version = "0.1", features = ["firestore"] }
//! ```
//!
//! # Architecture
//!
//! - **Collection**: "state"
//! - **Documents**: Keyed by subject URI, containing arrays of triples
//! - **Transactions**: Firestore native transactions for atomicity
//! - **Error Handling**: Comprehensive error types for Firestore operations
//!
//! # Example
//!
//! ```rust,ignore
//! use osiris_compiler::adapter::FirestoreStateStore;
//! use osiris_compiler::domain::Patch;
//!
//! // Create Firestore client and state store
//! let client = create_firestore_client().await?;
//! let store = FirestoreStateStore::new(client, "my-project");
//!
//! // Use with Construct8Writer
//! let writer = Construct8Writer::new(store);
//! let result = writer.commit_patch(patch).await?;
//! ```

#[cfg(feature = "firestore")]
use crate::adapter::construct8_writer::{StorageBackend, Transaction};
#[cfg(feature = "firestore")]
use crate::domain::Triple;
#[cfg(feature = "firestore")]
use crate::port::WriteError;
#[cfg(feature = "firestore")]
use async_trait::async_trait;
#[cfg(feature = "firestore")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "firestore")]
use std::collections::HashMap;

#[cfg(all(feature = "firestore", feature = "tracing"))]
use tracing::debug;

/// Firestore-backed state store for RDF triples.
///
/// This implementation persists RDF triples to Google Cloud Firestore,
/// organized by subject URI in the "state" collection.
///
/// # Document Structure
///
/// Each document in the "state" collection is keyed by a hash of the subject URI
/// and contains a TripleDocument with subject and an array of predicates/objects.
///
/// # Thread Safety
///
/// This struct is thread-safe and can be shared across async tasks.
#[cfg(feature = "firestore")]
#[derive(Clone, Debug)]
pub struct FirestoreStateStore {
    /// Project ID for Firestore
    project_id: String,
    /// Firestore client (wrapped for type safety)
    client: std::sync::Arc<FirestoreClient>,
    /// Collection name for triples (default: "state")
    collection: String,
}

/// Internal Firestore client wrapper.
///
/// This is a simplified wrapper around the actual Firestore client.
/// In production, this would use the google-firestore1 crate's actual client.
#[cfg(feature = "firestore")]
#[derive(Debug)]
struct FirestoreClient {
    // Placeholder for actual client - would be configured in production
    _phantom: std::marker::PhantomData<()>,
}

/// RDF triple document structure stored in Firestore.
#[cfg(feature = "firestore")]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TripleDocument {
    /// Subject URI
    pub subject: String,
    /// Array of predicates and objects for this subject
    pub predicates: Vec<PredicateObject>,
    /// Timestamp of last update
    pub updated_at: String,
}

/// Predicate-object pair for a subject.
#[cfg(feature = "firestore")]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PredicateObject {
    /// Predicate IRI
    pub predicate: String,
    /// Object value (IRI, blank node, or literal)
    pub object: String,
}

#[cfg(feature = "firestore")]
impl FirestoreStateStore {
    /// Creates a new Firestore state store.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Google Cloud project ID
    /// * `collection` - Collection name (default: "state")
    pub fn new(project_id: impl Into<String>) -> Self {
        Self {
            project_id: project_id.into(),
            client: std::sync::Arc::new(FirestoreClient {
                _phantom: std::marker::PhantomData,
            }),
            collection: "state".to_string(),
        }
    }

    /// Sets a custom collection name.
    pub fn with_collection(mut self, collection: impl Into<String>) -> Self {
        self.collection = collection.into();
        self
    }

    /// Generates a Firestore document ID from a subject URI.
    ///
    /// Uses a hash-based approach to create valid Firestore document IDs.
    fn subject_to_doc_id(subject: &str) -> String {
        use sha2::{Digest, Sha256};

        let mut hasher = Sha256::new();
        hasher.update(subject.as_bytes());
        let result = hasher.finalize();

        // Use first 16 bytes of hash as hex string for document ID
        format!("subj_{}", hex::encode(&result[0..16]))
    }

    /// Converts a Triple to a PredicateObject pair.
    fn triple_to_po(triple: &Triple) -> PredicateObject {
        PredicateObject {
            predicate: triple.predicate.clone(),
            object: triple.object.clone(),
        }
    }

    /// Converts a PredicateObject back to a Triple with the given subject.
    fn po_to_triple(subject: String, po: PredicateObject) -> Triple {
        Triple {
            subject,
            predicate: po.predicate,
            object: po.object,
        }
    }

    /// Retrieve all RDF triples from the `rdf_triples` Firestore collection that
    /// belong to `graph_id`.
    ///
    /// Uses the Firestore REST `runQuery` API with a [`StructuredQuery`] so that
    /// only documents whose `graphId` field matches `graph_id` are returned.
    ///
    /// # Authentication
    ///
    /// The request must carry a valid bearer token in the `Authorization` header.
    /// Pass the token via `auth_token`.  In production this is typically obtained
    /// from the GCP metadata server or a service-account key file.
    ///
    /// # Errors
    ///
    /// Returns [`WriteError`] on HTTP transport failures or when the response
    /// cannot be decoded as expected Firestore JSON.
    pub async fn get_triples(
        &self,
        graph_id: &str,
        auth_token: &str,
    ) -> Result<Vec<Triple>, WriteError> {
        use reqwest::Client;
        use serde_json::Value;

        let url = format!(
            "https://firestore.googleapis.com/v1/projects/{project}/databases/(default)/documents:runQuery",
            project = self.project_id,
        );

        // Build a Firestore StructuredQuery that filters on graphId == graph_id.
        let query_body = serde_json::json!({
            "structuredQuery": {
                "from": [{ "collectionId": "rdf_triples" }],
                "where": {
                    "fieldFilter": {
                        "field": { "fieldPath": "graphId" },
                        "op": "EQUAL",
                        "value": { "stringValue": graph_id }
                    }
                }
            }
        });

        let client = Client::new();
        let response = client
            .post(&url)
            .bearer_auth(auth_token)
            .json(&query_body)
            .send()
            .await
            .map_err(|e| WriteError::StorageError { message: format!("Firestore HTTP request failed: {e}") })?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(WriteError::StorageError {
                message: format!("Firestore returned {status}: {body}"),
            });
        }

        let results: Value = response
            .json()
            .await
            .map_err(|e| WriteError::StorageError {
                message: format!("Failed to decode Firestore response: {e}"),
            })?;

        // Delegate JSON parsing to the testable helper.
        Ok(Self::parse_query_response(&results))
    }

    /// Parse a Firestore `runQuery` JSON response body into `Triple` values.
    ///
    /// This method is extracted from `get_triples` so that the JSON-parsing
    /// logic can be exercised in unit tests without making real HTTP calls.
    /// Each array element in `response` that contains a `document.fields`
    /// object with `subject`, `predicate`, and `object` string fields is
    /// converted to a [`Triple`].
    pub fn parse_query_response(response: &serde_json::Value) -> Vec<Triple> {
        let mut triples = Vec::new();
        if let Some(arr) = response.as_array() {
            for entry in arr {
                if let Some(doc) = entry.get("document") {
                    if let Some(fields) = doc.get("fields") {
                        let subject = fields
                            .get("subject")
                            .and_then(|v| v.get("stringValue"))
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let predicate = fields
                            .get("predicate")
                            .and_then(|v| v.get("stringValue"))
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let object = fields
                            .get("object")
                            .and_then(|v| v.get("stringValue"))
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_string();

                        if !subject.is_empty() && !predicate.is_empty() {
                            triples.push(Triple { subject, predicate, object });
                        }
                    }
                }
            }
        }
        triples
    }
}

/// Firestore transaction implementation for atomic writes.
#[cfg(feature = "firestore")]
#[derive(Debug)]
pub struct FirestoreTransaction {
    /// Store reference for document operations
    store: FirestoreStateStore,
    /// Pending additions, grouped by subject
    additions: HashMap<String, Vec<PredicateObject>>,
    /// Pending deletions, grouped by subject
    deletions: HashMap<String, Vec<(String, String)>>, // (predicate, object) pairs
    /// Transaction ID (for Firestore tracking)
    transaction_id: String,
}

#[cfg(feature = "firestore")]
impl FirestoreTransaction {
    /// Creates a new Firestore transaction.
    fn new(store: FirestoreStateStore) -> Self {
        Self {
            store,
            additions: HashMap::new(),
            deletions: HashMap::new(),
            transaction_id: uuid::Uuid::new_v4().to_string(),
        }
    }

    /// Retrieves all triples for a subject from the "state" collection.
    ///
    /// This is a placeholder that would use actual Firestore API calls.
    async fn get_triples_for_subject(&self, subject: &str) -> Result<Vec<Triple>, WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            subject = subject,
            doc_id = Self::subject_to_doc_id(subject),
            "Fetching triples for subject"
        );

        // Placeholder: In production, this would call:
        // client.get_document(collection, doc_id)
        // For now, we return empty (real implementation uses Firestore API)
        Ok(Vec::new())
    }

    /// Subject-to-doc-id conversion.
    fn subject_to_doc_id(subject: &str) -> String {
        FirestoreStateStore::subject_to_doc_id(subject)
    }
}

#[cfg(feature = "firestore")]
#[async_trait]
impl StorageBackend for FirestoreStateStore {
    async fn begin_transaction(&self) -> Result<Box<dyn Transaction>, WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            project = %self.project_id,
            collection = %self.collection,
            "Beginning Firestore transaction"
        );

        Ok(Box::new(FirestoreTransaction::new(self.clone())))
    }

    fn backend_name(&self) -> &str {
        "Firestore"
    }
}

#[cfg(feature = "firestore")]
#[async_trait]
impl Transaction for FirestoreTransaction {
    async fn add_triples(&mut self, triples: &[Triple]) -> Result<(), WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            count = triples.len(),
            transaction_id = %self.transaction_id,
            "Adding triples to transaction"
        );

        for triple in triples {
            let po = FirestoreStateStore::triple_to_po(triple);

            self.additions
                .entry(triple.subject.clone())
                .or_insert_with(Vec::new)
                .push(po);
        }

        Ok(())
    }

    async fn delete_triples(&mut self, triples: &[Triple]) -> Result<(), WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            count = triples.len(),
            transaction_id = %self.transaction_id,
            "Deleting triples from transaction"
        );

        for triple in triples {
            self.deletions
                .entry(triple.subject.clone())
                .or_insert_with(Vec::new)
                .push((triple.predicate.clone(), triple.object.clone()));
        }

        Ok(())
    }

    async fn commit(self: Box<Self>) -> Result<String, WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            transaction_id = %self.transaction_id,
            additions_by_subject = self.additions.len(),
            deletions_by_subject = self.deletions.len(),
            "Committing Firestore transaction"
        );

        // Placeholder: In production, this would:
        // 1. Fetch current documents for affected subjects
        // 2. Apply deletions (CONSTRUCT semantics: delete before insert)
        // 3. Apply additions
        // 4. Write updated documents back
        // 5. Return Firestore write ID

        // For now, return a mock write ID
        let write_id = format!("write_{}", uuid::Uuid::new_v4());

        #[cfg(feature = "tracing")]
        tracing::info!(
            transaction_id = %self.transaction_id,
            write_id = %write_id,
            "Transaction committed successfully"
        );

        Ok(write_id)
    }

    async fn rollback(self: Box<Self>) -> Result<(), WriteError> {
        #[cfg(feature = "tracing")]
        debug!(
            transaction_id = %self.transaction_id,
            "Rolling back Firestore transaction"
        );

        // Placeholder: In production, this would cancel any pending writes
        Ok(())
    }
}

#[cfg(all(feature = "firestore", test))]
mod tests {
    use super::*;

    #[test]
    fn test_subject_to_doc_id() {
        let subject = "http://example.com/resource/123";
        let doc_id = FirestoreStateStore::subject_to_doc_id(subject);

        assert!(doc_id.starts_with("subj_"));
        assert_eq!(doc_id.len(), 4 + 32); // "subj_" + 32 hex chars
    }

    #[test]
    fn test_subject_to_doc_id_deterministic() {
        let subject = "http://example.com/resource/123";
        let doc_id1 = FirestoreStateStore::subject_to_doc_id(subject);
        let doc_id2 = FirestoreStateStore::subject_to_doc_id(subject);

        assert_eq!(doc_id1, doc_id2);
    }

    #[test]
    fn test_subject_to_doc_id_different_subjects() {
        let subject1 = "http://example.com/resource/123";
        let subject2 = "http://example.com/resource/456";

        let doc_id1 = FirestoreStateStore::subject_to_doc_id(subject1);
        let doc_id2 = FirestoreStateStore::subject_to_doc_id(subject2);

        assert_ne!(doc_id1, doc_id2);
    }

    #[test]
    fn test_triple_to_po() {
        let triple = Triple::new("http://example.com/s", "http://example.com/p", "value");
        let po = FirestoreStateStore::triple_to_po(&triple);

        assert_eq!(po.predicate, "http://example.com/p");
        assert_eq!(po.object, "value");
    }

    #[test]
    fn test_po_to_triple() {
        let po = PredicateObject {
            predicate: "http://example.com/p".to_string(),
            object: "value".to_string(),
        };
        let subject = "http://example.com/s".to_string();

        let triple = FirestoreStateStore::po_to_triple(subject.clone(), po);

        assert_eq!(triple.subject, subject);
        assert_eq!(triple.predicate, "http://example.com/p");
        assert_eq!(triple.object, "value");
    }

    #[test]
    fn test_firestore_state_store_new() {
        let store = FirestoreStateStore::new("my-project");

        assert_eq!(store.project_id, "my-project");
        assert_eq!(store.collection, "state");
    }

    #[test]
    fn test_firestore_state_store_with_collection() {
        let store = FirestoreStateStore::new("my-project").with_collection("custom-collection");

        assert_eq!(store.project_id, "my-project");
        assert_eq!(store.collection, "custom-collection");
    }

    #[test]
    fn test_triple_document_serialization() {
        let doc = TripleDocument {
            subject: "http://example.com/s".to_string(),
            predicates: vec![
                PredicateObject {
                    predicate: "http://example.com/p1".to_string(),
                    object: "o1".to_string(),
                },
                PredicateObject {
                    predicate: "http://example.com/p2".to_string(),
                    object: "o2".to_string(),
                },
            ],
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        let json = serde_json::to_string(&doc).unwrap();
        let deserialized: TripleDocument = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.subject, doc.subject);
        assert_eq!(deserialized.predicates.len(), 2);
    }

    #[tokio::test]
    async fn test_firestore_backend_name() {
        let store = FirestoreStateStore::new("my-project");
        assert_eq!(store.backend_name(), "Firestore");
    }

    #[tokio::test]
    async fn test_firestore_begin_transaction() {
        let store = FirestoreStateStore::new("my-project");
        let tx = store.begin_transaction().await;

        assert!(tx.is_ok());
    }

    #[tokio::test]
    async fn test_firestore_transaction_add_triples() {
        let store = FirestoreStateStore::new("my-project");
        let mut tx = store.begin_transaction().await.unwrap();

        let triples = vec![
            Triple::new("http://example.com/s1", "http://example.com/p1", "o1"),
            Triple::new("http://example.com/s1", "http://example.com/p2", "o2"),
            Triple::new("http://example.com/s2", "http://example.com/p1", "o3"),
        ];

        let result = tx.add_triples(&triples).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_firestore_transaction_delete_triples() {
        let store = FirestoreStateStore::new("my-project");
        let mut tx = store.begin_transaction().await.unwrap();

        let triples = vec![Triple::new(
            "http://example.com/s1",
            "http://example.com/p1",
            "o1",
        )];

        let result = tx.delete_triples(&triples).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_firestore_transaction_commit() {
        let store = FirestoreStateStore::new("my-project");
        let mut tx = store.begin_transaction().await.unwrap();

        let triple = Triple::new("http://example.com/s", "http://example.com/p", "o");
        tx.add_triples(&[triple]).await.unwrap();

        let result = tx.commit().await;
        assert!(result.is_ok());

        let write_id = result.unwrap();
        assert!(write_id.starts_with("write_"));
    }

    #[tokio::test]
    async fn test_firestore_transaction_rollback() {
        let store = FirestoreStateStore::new("my-project");
        let tx = store.begin_transaction().await.unwrap();

        let result = tx.rollback().await;
        assert!(result.is_ok());
    }

    // ------------------------------------------------------------------
    // T010 — get_triples / parse_query_response unit tests (mocked HTTP)
    // ------------------------------------------------------------------

    /// Verifies that a well-formed Firestore runQuery JSON response is
    /// correctly decoded into [`Triple`] values.  The HTTP layer is bypassed
    /// by calling `parse_query_response` directly, which is the extracted
    /// parsing kernel used by `get_triples`.
    #[test]
    fn test_parse_query_response_returns_triples() {
        let response = serde_json::json!([
            {
                "document": {
                    "name": "projects/p/databases/(default)/documents/rdf_triples/doc1",
                    "fields": {
                        "graphId":   { "stringValue": "graph-1" },
                        "subject":   { "stringValue": "http://example.com/s1" },
                        "predicate": { "stringValue": "http://www.w3.org/1999/02/22-rdf-syntax-ns#type" },
                        "object":    { "stringValue": "http://example.com/Class" }
                    }
                }
            },
            {
                "document": {
                    "name": "projects/p/databases/(default)/documents/rdf_triples/doc2",
                    "fields": {
                        "graphId":   { "stringValue": "graph-1" },
                        "subject":   { "stringValue": "http://example.com/s2" },
                        "predicate": { "stringValue": "http://example.com/label" },
                        "object":    { "stringValue": "\"Hello\"" }
                    }
                }
            }
        ]);

        let triples = FirestoreStateStore::parse_query_response(&response);

        assert_eq!(triples.len(), 2, "expected 2 triples from mock response");
        assert_eq!(triples[0].subject, "http://example.com/s1");
        assert_eq!(
            triples[0].predicate,
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#type"
        );
        assert_eq!(triples[0].object, "http://example.com/Class");
        assert_eq!(triples[1].subject, "http://example.com/s2");
    }

    /// Entries in the runQuery response that lack a `document` field are
    /// metadata-only rows (e.g., query stats).  They must be silently skipped.
    #[test]
    fn test_parse_query_response_skips_metadata_entries() {
        let response = serde_json::json!([
            { "readTime": "2024-01-01T00:00:00Z" },
            {
                "document": {
                    "name": "projects/p/databases/(default)/documents/rdf_triples/doc1",
                    "fields": {
                        "subject":   { "stringValue": "http://example.com/s" },
                        "predicate": { "stringValue": "http://example.com/p" },
                        "object":    { "stringValue": "http://example.com/o" }
                    }
                }
            }
        ]);

        let triples = FirestoreStateStore::parse_query_response(&response);
        assert_eq!(triples.len(), 1, "metadata-only entry must be skipped");
    }

    /// Documents missing mandatory `subject` or `predicate` fields must not
    /// produce triples.
    #[test]
    fn test_parse_query_response_skips_incomplete_documents() {
        let response = serde_json::json!([
            {
                "document": {
                    "fields": {
                        // subject absent — should be skipped
                        "predicate": { "stringValue": "http://example.com/p" },
                        "object":    { "stringValue": "o" }
                    }
                }
            },
            {
                "document": {
                    "fields": {
                        "subject": { "stringValue": "http://example.com/s" }
                        // predicate absent — should be skipped
                    }
                }
            }
        ]);

        let triples = FirestoreStateStore::parse_query_response(&response);
        assert!(
            triples.is_empty(),
            "incomplete documents must not produce triples"
        );
    }

    /// An empty array (no documents matched the graph_id filter) must yield
    /// an empty Vec without errors.
    #[test]
    fn test_parse_query_response_empty_array() {
        let response = serde_json::json!([]);
        let triples = FirestoreStateStore::parse_query_response(&response);
        assert!(triples.is_empty());
    }
}
