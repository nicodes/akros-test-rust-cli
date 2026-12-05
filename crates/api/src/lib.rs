pub fn decimal(value: u64) -> String {
    itoa::Buffer::new().format(value).to_owned()
}

#[cfg(test)]
mod tests {
    use super::decimal;

    #[test]
    fn formats_decimal() {
        assert_eq!(decimal(72), "72");
    }
}
