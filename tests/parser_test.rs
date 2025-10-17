#[cfg(test)]
mod tests {
    use avro_rs::parse;

    #[test]
    fn test_parse_basic() {
        assert_eq!(parse("amar sOnar bangla"), "আমার সোনার বাংলা");
        assert_eq!(parse("karar OI lOUh kopaT"), "কারার ঐ লৌহ কপাট");
        assert_eq!(parse("ami banglay gan gai"), "আমি বাংলায় গান গাই");
    }

    #[test]
    fn test_parse_empty_string() {
        assert_eq!(parse(""), "");
    }

    #[test]
    fn test_parse_single_word() {
        assert_eq!(parse("ami"), "আমি");
        assert_eq!(parse("bangla"), "বাংলা");
        assert_eq!(parse("songghat"), "সংঘাত");
        assert_ne!(parse("kotha"), "কোথা"); // negative test
        assert_eq!(parse("cikit``sa"), "চিকিৎসা");
        assert_eq!(parse("nistobdho"), "নিস্তব্ধ");
        assert_eq!(parse("shikkha"), "শিক্ষা");
        assert_eq!(parse("brriShTi"), "বৃষ্টি");
        assert_eq!(parse("chobi"), "ছবি");
        assert_eq!(parse("ghor"), "ঘর");
        assert_eq!(parse("kotha"), "কথা");
    }

    #[test]
    fn test_parse_with_punctuation_preserves_nonletters() {
        let input = "ami, ar tumi! 123";
        let output = parse(input);
        assert!(output.contains("ami") == false);
        assert!(output.contains(","));
        assert!(output.contains("১২৩"));
    }

    #[test]
    fn test_parse_case_insensitive_for_specified_chars() {
        let a = parse("ami banglar");
        let b = parse("Ami Banglar");
        let c = parse("AMi BAnglar");
        assert_eq!(a, b);
        assert_eq!(a, c);
    }

    #[test]
    fn test_parse_preserves_unknown_or_unmapped_chars() {
        let input = "ami 😀 ক";
        let output = parse(input);
        assert!(output.contains("😀"));
        assert!(output.contains('ক'));
    }
}
