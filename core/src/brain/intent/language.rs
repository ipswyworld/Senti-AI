pub fn detect(query: &str) -> String {
    let q = query.to_lowercase();
    let swahili_words = ["kodi", "mshahara", "bajeti", "madeni", "yashinda", "mimi", "nanizidi", "habari", "sana", "jambo"];
    if swahili_words.iter().any(|&w| q.contains(w)) {
        "sw".to_string()
    } else {
        "en".to_string()
    }
}
