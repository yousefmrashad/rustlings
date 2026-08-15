fn mutateew(mut s: String) -> String {
    s.push_str(", world");
    s
}
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
fn main() {
    let s = "Hello, world!";
    let se = first_word(s);
    println!("{se}")
    // let s = mutateew(s);
    // println!("{s}")
}
