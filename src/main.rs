use std::path::Path;


fn main() {
    let path = get_args();
    // go over all the files handle each .rs file
    list_dir(Path::new(&path));
}

fn get_args() -> String {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 2 {
        eprintln!("Usage: {} PATH", args[0]);
        std::process::exit(1);
    }

    args[1].to_owned()
}


fn list_dir(path: &Path) {
    //println!("path: {:?}", path);
    match path.read_dir() {
        Ok(dh) => {  // A ReadDir instance
            for entry in dh {
                //println!("{:?}", entry);
                if let Ok(entry) = entry {
                    if entry.path().is_dir() {
                        //println!("DIR {}", entry.path().display());
                        list_dir(&entry.path());
                    }
                    if entry.path().is_file() {
                        if let Some(ext) = entry.path().extension() {
                            if let Some(ext) = ext.to_str() {
                                if ext == "rs" {
                                    println!("{:?}", entry.path());
                                }
                            }
                        }
                        //.ends_with(".rs")) {
                        //    println!("FILE: {}", entry.path().display());
                        //}
                    }
                }
            }
        },
        Err(err) => println!("Could not open directory '{:?}': {}", path, err),
    }
}

