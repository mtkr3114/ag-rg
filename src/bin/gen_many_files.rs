use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

fn main() {
    let root = Path::new("test_data_many");
    if root.exists() {
        fs::remove_dir_all(root).unwrap();
    }
    fs::create_dir(root).unwrap();

    let content = "This is a small file. It does not contain the secret.\n";
    let target = "This is a small file. It contains the SECRET_KEY here.\n";

    // 100 directories, 100 files each = 10,000 files
    for dir_idx in 0..100 {
        let dir_path = root.join(format!("dir_{}", dir_idx));
        fs::create_dir(&dir_path).unwrap();

        for file_idx in 0..100 {
            let file_path = dir_path.join(format!("file_{}.txt", file_idx));
            let mut file = File::create(file_path).unwrap();
            
            // Occasional match
            if file_idx == 50 {
                file.write_all(target.as_bytes()).unwrap();
            } else {
                file.write_all(content.as_bytes()).unwrap();
            }
        }
    }
    println!("Generated 10,000 files in test_data_many/");
}
