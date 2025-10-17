#[cfg(test)]
mod tests {
    use avro_rs::transliterate::transliterate;
    
     #[test]
    fn test_translate_basic() {
        assert_eq!(transliterate("a", None, None), Some("আ"));
        assert_eq!(transliterate("b", None, None), Some("ব"));
        assert_eq!(transliterate("k", None, None), Some("ক"));
        assert_eq!(transliterate("kh", None, None), Some("খ"));
        assert_eq!(transliterate("g", None, None), Some("গ"));
        assert_eq!(transliterate("gh", None, None), Some("ঘ"));
        assert_eq!(transliterate("ng", None, None), Some("ং"));
        assert_eq!(transliterate("c", None, None), Some("চ"));
        assert_eq!(transliterate("ch", None, None), Some("ছ"));
        assert_eq!(transliterate("j", None, None), Some("জ"));
        assert_eq!(transliterate("jh", None, None), Some("ঝ"));
        assert_eq!(transliterate("NG", None, None), Some("ঞ"));
        assert_eq!(transliterate("T", None, None), Some("ট"));
        assert_eq!(transliterate("Th", None, None), Some("ঠ"));
        assert_eq!(transliterate("D", None, None), Some("ড"));
        assert_eq!(transliterate("Dh", None, None), Some("ঢ"));
        assert_eq!(transliterate("n", None, None), Some("ন"));
        assert_eq!(transliterate("p", None, None), Some("প"));
        assert_eq!(transliterate("ph", None, None), Some("ফ"));
        assert_eq!(transliterate("f", None, None), Some("ফ"));
        assert_eq!(transliterate("v", None, None), Some("ভ"));
        assert_eq!(transliterate("bh", None, None), Some("ভ"));
        assert_eq!(transliterate("m", None, None), Some("ম"));
        assert_eq!(transliterate("z", None, None), Some("য"));
        assert_eq!(transliterate("r", None, None), Some("র"));
        assert_eq!(transliterate("l", None, None), Some("ল"));
        assert_eq!(transliterate("sh", None, None), Some("শ"));
        assert_eq!(transliterate("s", None, None), Some("স"));
        assert_eq!(transliterate("h", None, None), Some("হ"));
    }

    #[test]
    fn test_translate_with_context() {
        assert_eq!(transliterate("a", Some('e'), None), Some("য়া"));
        assert_eq!(transliterate("a", Some(','), None), Some("আ"));
        assert_eq!(transliterate("i", Some('a'), None), Some("ই"));
        assert_eq!(transliterate("u", Some('m'), None), Some("ু"));
        assert_eq!(transliterate("x", Some('b'), None), Some("ক্স"));
    }

    #[test]
    fn test_translate_symbols() {
        assert_eq!(transliterate(".", None, None), Some("।"));
        assert_eq!(transliterate(",", None, None), Some(","));
        assert_eq!(transliterate("0", None, None), Some("০"));
        assert_eq!(transliterate("1", None, None), Some("১"));
        assert_eq!(transliterate("2", None, None), Some("২"));
        assert_eq!(transliterate("3", None, None), Some("৩"));
        assert_eq!(transliterate("4", None, None), Some("৪"));
        assert_eq!(transliterate("5", None, None), Some("৫"));
        assert_eq!(transliterate("6", None, None), Some("৬"));
        assert_eq!(transliterate("7", None, None), Some("৭"));
        assert_eq!(transliterate("8", None, None), Some("৮"));
        assert_eq!(transliterate("9", None, None), Some("৯"));
        assert_eq!(transliterate(":", None, None), Some("ঃ"));
        assert_eq!(transliterate(":`", None, None), Some(":"));
        assert_eq!(transliterate("`", None, None), Some(""));
        assert_eq!(transliterate(",,", None, None), Some("্"));
    }

    #[test]
    fn test_translate_case() {
        assert_eq!(transliterate("A", None, None), None);
        assert_eq!(transliterate("B", None, None), None);
        assert_eq!(transliterate("K", None, None), None);
    }

    #[test]
    fn test_translate_none() {
        assert_eq!(transliterate("X", None, None), None);
        assert_eq!(transliterate("1a", None, None), None);
        assert_eq!(transliterate("@", None, None), None);
    }

    #[test]
    fn test_conjunctions() {
        assert_eq!(transliterate("ng", None, None), Some("ং"));
        assert_eq!(transliterate("NG", None, None), Some("ঞ"));
        assert_eq!(transliterate("bdh", None, None), Some("ব্ধ"));
        assert_eq!(transliterate("tt", None, None), Some("ত্ত"));
        assert_eq!(transliterate("tth", None, None), Some("ত্থ"));
        assert_eq!(transliterate("kk", None, None), Some("ক্ক"));
        assert_eq!(transliterate("gg", None, None), Some("জ্ঞ"));
    }
}