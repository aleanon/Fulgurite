// M100/T100.14: the accepting direction, each print with its own reason.
fn hook(msg: &str) {
    // stderr: the default hook, where a diagnostic goes when nothing is set
    eprintln!("{msg}");
    // stderr: and its echo, for the fixture
    eprintln!("{msg} again");
}

#[cfg(test)]
mod tests {
    fn quiet() {
        eprintln!("test code");
    }
}
