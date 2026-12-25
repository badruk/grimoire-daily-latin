//! Turns data/prosa.txt and data/poesia.txt into `$OUT_DIR/passages.rs`.

use std::fmt::Write as _;
use std::{env, fs, path::Path};

fn main() {
    let mut out = String::from("static LISTS: [&[(&str, &str)]; 6] = [\n");
    for kind in ["prosa", "poesia"] {
        let file = format!("data/{kind}.txt");
        println!("cargo:rerun-if-changed={file}");
        let text = fs::read_to_string(&file).unwrap();
        let groups: Vec<&str> = text.split('@').skip(1).collect();
        assert_eq!(groups.len(), 3, "{file}");
        for (group, level) in groups.iter().zip(["facile", "medio", "difficile"]) {
            let mut passages = group.split("\n#");
            assert_eq!(passages.next(), Some(&*format!("{kind} {level}")), "{file}: lists out of order");
            out.push_str("&[\n");
            for p in passages {
                let (head, body) = p.split_once('\n').expect("a passage without text");
                // before the bar, the author's number in Perseus, for tools/verify.py
                let (_, cite) = head.split_once('|').expect("a passage without its source");
                writeln!(out, "({cite:?}, {body:?}),").unwrap();
            }
            out.push_str("],\n");
        }
    }
    out.push_str("];\n");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("passages.rs"), out).unwrap();
}
