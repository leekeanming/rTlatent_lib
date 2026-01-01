use wasm_bindgen::prelude::*;       // Required to use #[wasm_bindgen]
use regex::Regex;                  // For text tokenization
use std::collections::HashMap;     // For counting terms

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// --- tokenization: split to lowercase word tokens ---
fn tokenize(text: &str) -> Vec<String> {
    // Regex \w+ matches sequences of word characters (letters, digits, underscore)
    let re = Regex::new(r"\w+").unwrap();
    re.find_iter(text)
      .map(|m| m.as_str().to_lowercase())  // convert each match to a lowercase String
      .collect()
}

// --- term frequencies: relative frequency per token ---
fn term_frequencies(tokens: &[String]) -> HashMap<String, f64> {
    let mut freqs: HashMap<String, f64> = HashMap::new();
    let total = tokens.len() as f64;
    if total == 0.0 {
        return freqs;
    }
    for t in tokens {
        *freqs.entry(t.clone()).or_insert(0.0) += 1.0;
    }
    for v in freqs.values_mut() {
        *v /= total;
    }
    freqs
}

// --- cosine similarity between two equal-length vectors ---
fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    // Compute dot product a·b
    let dot: f64 = a.iter().zip(b).map(|(x,y)| x * y).sum();
    // Compute magnitudes |a| and |b|
    let mag_a = a.iter().map(|x| x*x).sum::<f64>().sqrt();
    let mag_b = b.iter().map(|x| x*x).sum::<f64>().sqrt();
    if mag_a > 0.0 && mag_b > 0.0 {
        dot / (mag_a * mag_b)
    } else {
        0.0  // If one vector is zero, similarity is 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

// --- exported to JS: compute similarity between document text and query ---
#[wasm_bindgen]
pub fn query_similarity(text: &str, query: &str) -> f64 {
    // Tokenize both document text and query
    let doc_tokens = tokenize(text);
    let query_tokens = tokenize(query);
    // Compute term frequencies (TF)
    let doc_tf = term_frequencies(&doc_tokens);
    let query_tf = term_frequencies(&query_tokens);
    // Build vectors aligned to query terms
    let mut doc_vec = Vec::<f64>::with_capacity(query_tf.len());
    let mut query_vec = Vec::<f64>::with_capacity(query_tf.len());
    for term in query_tf.keys() {
        let q_val = *query_tf.get(term).unwrap_or(&0.0);
        let d_val = *doc_tf.get(term).unwrap_or(&0.0);
        query_vec.push(q_val);
        doc_vec.push(d_val);
    }
    // Compute cosine similarity between the two TF vectors
    cosine_similarity(&doc_vec, &query_vec)
}

#[wasm_bindgen]
pub fn index_texts(json_texts: &str) -> String {
    // Example: json_texts might be '[{"id":"1","text":"Hello world"}]'.
    let docs: Vec<serde_json::Value> = serde_json::from_str(json_texts).unwrap_or_default();
    // ... compute TF-IDF vectors for docs ...
    let result = serde_json::json!({ "docs": docs });
    serde_json::to_string(&result).unwrap_or_default()
}
