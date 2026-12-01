use std::fs;


pub fn get_vec_of_u64_from_file(file_path: String) -> Vec<u64>{
    let contents = fs::read_to_string(file_path)
        .expect("failed to read file");
    contents.split_whitespace().map(|s| s.trim())
    .filter(|s| !s.is_empty())
    .map(|s| s.parse().unwrap())
    .collect()
}