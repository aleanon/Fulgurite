// M100/T100.14: one `// stderr:` reason above two prints. It binds to the
// first; the second (line 7) has none, and the scan must say so.
fn hook(msg: &str) {
    // stderr: the default hook, where a diagnostic goes when nothing is set
    eprintln!("{msg}");
    let _ = msg.len();
    eprintln!("{msg} again");
}

#[cfg(test)]
mod tests {
    fn quiet() {
        eprintln!("test code");
    }
}
