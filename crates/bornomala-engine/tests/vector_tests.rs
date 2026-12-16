use bornomala_engine::{
    amount_to_bangla_words, amount_to_english_words, convert_digits, get_preloaded_fonts,
    gregorian_to_bangla, AutostartManager, BanglaConverter, BornomalaEngine, FontInstallScope,
    InputScheme, KeyEvent, StartupOptions, TextEdit, REGISTRY_RUN_KEY, REGISTRY_VALUE_NAME,
};

#[test]
fn test_unicode_typing_vectors() {
    let mut engine = BornomalaEngine::new(InputScheme::ClassicUnicode);

    // 1. Single consonant ক (key 'j', KeyCode 74)
    let ev = KeyEvent::new_down(74, Some('j'), false, false, false);
    let act = engine.process_key(&ev);
    assert_eq!(act.edits, vec![TextEdit::Insert("ক".to_string())]);

    // Reset
    engine.reset_all_states();

    // 2. Pre-base i-kar 'd' (KeyCode 68) followed by 'j' (KeyCode 74) -> কি
    let ev1 = KeyEvent::new_down(68, Some('d'), false, false, false);
    let act1 = engine.process_key(&ev1);
    assert_eq!(act1.composition, Some("ি".to_string()));

    let ev2 = KeyEvent::new_down(74, Some('j'), false, false, false);
    let act2 = engine.process_key(&ev2);
    assert_eq!(act2.edits, vec![TextEdit::Insert("কি".to_string())]);

    // Reset
    engine.reset_all_states();

    // 3. Pre-base e-kar 'c' (KeyCode 67) followed by 'j' (KeyCode 74) -> কে
    let ev1 = KeyEvent::new_down(67, Some('c'), false, false, false);
    let _ = engine.process_key(&ev1);
    let ev2 = KeyEvent::new_down(74, Some('j'), false, false, false);
    let act2 = engine.process_key(&ev2);
    assert_eq!(act2.edits, vec![TextEdit::Insert("কে".to_string())]);

    // 4. Split o-kar: 'c' + 'j' -> 'কে', then 'f' (a-kar) -> 'কো'
    let ev3 = KeyEvent::new_down(70, Some('f'), false, false, false);
    let act3 = engine.process_key(&ev3);
    assert_eq!(
        act3.edits,
        vec![TextEdit::ReplaceLast {
            count: 1,
            text: "কো".chars().last().unwrap().to_string()
        }]
    );
}

#[test]
fn test_retroactive_reph_behavior() {
    let mut engine = BornomalaEngine::new(InputScheme::ClassicUnicode);

    let apply_action = |doc: &mut String, act: &bornomala_engine::EngineAction| {
        for edit in &act.edits {
            match edit {
                TextEdit::Insert(s) => doc.push_str(s),
                TextEdit::ReplaceLast { count, text } => {
                    for _ in 0..*count {
                        doc.pop();
                    }
                    doc.push_str(text);
                }
                TextEdit::DeleteBack(count) => {
                    for _ in 0..*count {
                        doc.pop();
                    }
                }
                TextEdit::PassThrough => {}
            }
        }
    };

    // 1. Typing কর্মফল:
    // Step 1: 'j' (ক)
    let mut doc = String::new();
    let a1 = engine.process_key(&KeyEvent::new_down(74, Some('j'), false, false, false));
    apply_action(&mut doc, &a1);
    assert_eq!(doc, "ক");

    // Step 2: 'm' (ম)
    let a2 = engine.process_key(&KeyEvent::new_down(77, Some('m'), false, false, false));
    apply_action(&mut doc, &a2);
    assert_eq!(doc, "কম");

    // Step 3: Shift+A (Reph) -> transforms 'কম' into 'কর্ম' retroactively on 'ম'
    let a3 = engine.process_key(&KeyEvent::new_down(65, Some('A'), true, false, false));
    assert_eq!(
        a3.edits,
        vec![TextEdit::ReplaceLast {
            count: 1,
            text: "র্ম".to_string()
        }]
    );
    apply_action(&mut doc, &a3);
    assert_eq!(doc, "কর্ম");

    // Step 4: Shift+R (ফ)
    let a4 = engine.process_key(&KeyEvent::new_down(82, Some('R'), true, false, false));
    apply_action(&mut doc, &a4);
    assert_eq!(doc, "কর্মফ");

    // Step 5: Shift+V (ল)
    let a5 = engine.process_key(&KeyEvent::new_down(86, Some('V'), true, false, false));
    apply_action(&mut doc, &a5);
    assert_eq!(doc, "কর্মফল");

    // 2. Single consonant retroactive Reph: 'j' (ক) + Shift+A (Reph) -> র্ক
    engine.reset_all_states();
    doc.clear();
    let a1 = engine.process_key(&KeyEvent::new_down(74, Some('j'), false, false, false));
    apply_action(&mut doc, &a1);
    assert_eq!(doc, "ক");
    let a2 = engine.process_key(&KeyEvent::new_down(65, Some('A'), true, false, false));
    assert_eq!(
        a2.edits,
        vec![TextEdit::ReplaceLast {
            count: 1,
            text: "র্ক".to_string()
        }]
    );
    apply_action(&mut doc, &a2);
    assert_eq!(doc, "র্ক");

    // 3. Conjunct cluster retroactive Reph:
    // 'j' (ক) + 'g' (্) + Shift+N (ষ) -> 'ক্ষ'
    engine.reset_all_states();
    doc.clear();
    let a1 = engine.process_key(&KeyEvent::new_down(74, Some('j'), false, false, false));
    apply_action(&mut doc, &a1);
    let a2 = engine.process_key(&KeyEvent::new_down(71, Some('g'), false, false, false));
    apply_action(&mut doc, &a2);
    let a3 = engine.process_key(&KeyEvent::new_down(78, Some('N'), true, false, false));
    apply_action(&mut doc, &a3);
    assert_eq!(doc, "ক্ষ");

    // Press Shift+A (Reph) -> transforms 'ক্ষ' into 'র্ক্ষ'
    let a4 = engine.process_key(&KeyEvent::new_down(65, Some('A'), true, false, false));
    assert_eq!(
        a4.edits,
        vec![TextEdit::ReplaceLast {
            count: 3,
            text: "র্ক্ষ".to_string()
        }]
    );
    apply_action(&mut doc, &a4);
    assert_eq!(doc, "র্ক্ষ");

    // 4. Proactive Reph fallback (when buffer is empty at start of typing):
    engine.reset_all_states();
    doc.clear();
    let a1 = engine.process_key(&KeyEvent::new_down(65, Some('A'), true, false, false));
    assert!(a1.edits.is_empty());
    assert_eq!(a1.composition, Some("র্".to_string()));
    let a2 = engine.process_key(&KeyEvent::new_down(74, Some('j'), false, false, false));
    apply_action(&mut doc, &a2);
    assert_eq!(doc, "র্ক");
}

#[test]
fn test_ansi_typing_vectors() {
    let mut engine = BornomalaEngine::new(InputScheme::ClassicAnsi);

    // 1. Single key 'j' -> 'K'
    let ev = KeyEvent::new_down(74, Some('j'), false, false, false);
    let act = engine.process_key(&ev);
    assert_eq!(act.edits, vec![TextEdit::Insert("K".to_string())]);

    // Reset
    engine.reset_all_states();

    // 2. Conjunct sequence: 'j' (K) + 'g' (&) + 'j' (K) -> '°' (SutonnyMJ kka glyph)
    let ev1 = KeyEvent::new_down(74, Some('j'), false, false, false);
    let _ = engine.process_key(&ev1);
    let ev2 = KeyEvent::new_down(71, Some('g'), false, false, false);
    let _ = engine.process_key(&ev2);
    let ev3 = KeyEvent::new_down(74, Some('j'), false, false, false);
    let act3 = engine.process_key(&ev3);
    assert_eq!(
        act3.edits,
        vec![TextEdit::ReplaceLast {
            count: 2,
            text: "°".to_string()
        }]
    );
}

#[test]
fn test_phonetic_oracle_vectors() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    let test_cases = &[
        ("ami", "আমি"),
        ("bangla", "বাংলা"),
        ("amader", "আমাদের"),
        ("sOnar", "সোনার"),
        ("Dhaka", "ঢাকা"),
        ("bidyaloy", "বিদ্যালয়"),
        ("korrmo", "কর্ম"),
    ];

    for (roman, expected) in test_cases {
        engine.reset_all_states();
        for ch in roman.chars() {
            let ev = KeyEvent::new_down(ch as u32, Some(ch), ch.is_uppercase(), false, false);
            engine.process_key(&ev);
        }
        // Commit with Space commits the active live inline composition
        let space_ev = KeyEvent::new_down(32, Some(' '), false, false, false);
        let act = engine.process_key(&space_ev);
        let expected_with_space = format!("{} ", expected);
        assert_eq!(
            act.edits,
            vec![TextEdit::ReplaceLast {
                count: expected.chars().count(),
                text: expected_with_space
            }],
            "Mismatch on word {}",
            roman
        );
    }
}

#[test]
fn test_converter_bidirectional() {
    let converter = BanglaConverter::new();

    let cases = &[
        ("বাংলা", "evsjv"),
        ("কি", "wK"),
        ("কে", "‡K"),
        ("কো", "‡Kv"),
        ("ক্ক", "³"),
    ];

    for (u, a) in cases {
        let (ansi_out, _) = converter.unicode_to_ansi(u);
        assert_eq!(&ansi_out, a, "Failed unicode_to_ansi for {}", u);

        let uni_out = converter.ansi_to_unicode(a);
        assert_eq!(&uni_out, u, "Failed ansi_to_unicode for {}", a);
    }
}

#[test]
fn test_amount_in_words_bangla() {
    use bornomala_engine::{
        number_to_bangla_words, number_to_words_auto, NumberScript,
    };

    assert_eq!(
        amount_to_bangla_words(1234.50),
        "এক হাজার দুইশত চৌত্রিশ টাকা পঞ্চাশ পয়সা মাত্র"
    );
    assert_eq!(amount_to_bangla_words(500.00), "পাঁচশত টাকা মাত্র");
    assert_eq!(amount_to_bangla_words(100000.00), "এক লাখ টাকা মাত্র");
    assert_eq!(
        amount_to_bangla_words(25000000.00),
        "দুই কোটি পঞ্চাশ লাখ টাকা মাত্র"
    );

    // Plain number mode (no "টাকা মাত্র"; Paisa retained for decimals; joined শত)
    assert_eq!(number_to_bangla_words(420.0), "চারশত বিশ");
    assert_eq!(
        number_to_bangla_words(420.50),
        "চারশত বিশ এবং পঞ্চাশ পয়সা"
    );
    assert_eq!(
        number_to_words_auto("৪২০"),
        Some(("চারশত বিশ".to_string(), NumberScript::Bangla))
    );
    assert_eq!(
        number_to_words_auto("420"),
        Some(("Four Hundred Twenty".to_string(), NumberScript::English))
    );
}

#[test]
fn test_amount_in_words_english() {
    use bornomala_engine::number_to_english_words;

    assert_eq!(
        amount_to_english_words(1234.50),
        "One Thousand Two Hundred Thirty-Four Taka and Fifty Paisa Only"
    );
    assert_eq!(amount_to_english_words(500.00), "Five Hundred Taka Only");

    assert_eq!(number_to_english_words(420.0), "Four Hundred Twenty");
    assert_eq!(
        number_to_english_words(420.50),
        "Four Hundred Twenty and Fifty Paisa"
    );
}

#[test]
fn test_bangla_date_conversion() {
    // April 14, 2024 is 1 Baishakh 1431
    let b_date = gregorian_to_bangla(2024, 4, 14);
    assert_eq!(b_date.year, 1431);
    assert_eq!(b_date.month, 1);
    assert_eq!(b_date.day, 1);
    assert_eq!(b_date.format_bangla(), "১ বৈশাখ ১৪৩১");

    // December 16, 2024 is 1 Poush 1431
    let b_date2 = gregorian_to_bangla(2024, 12, 16);
    assert_eq!(b_date2.year, 1431);
    assert_eq!(b_date2.month, 9);
    assert_eq!(b_date2.day, 1);
    assert_eq!(b_date2.format_bangla(), "১ পৌষ ১৪৩১");
}

#[test]
fn test_digit_conversion() {
    assert_eq!(convert_digits("0123456789", true), "০১২৩৪৫৬৭৮৯");
    assert_eq!(convert_digits("০১২৩৪৫৬৭৮৯", false), "0123456789");
}

#[test]
fn test_autostart_manager_and_commands() {
    let mgr = AutostartManager::default();
    assert_eq!(mgr.app_name, REGISTRY_VALUE_NAME);
    let enable_cmd = mgr.generate_enable_command();
    assert!(enable_cmd.contains("reg add"));
    assert!(enable_cmd.contains(REGISTRY_RUN_KEY));
    assert!(enable_cmd.contains("--startup"));

    let disable_cmd = mgr.generate_disable_command();
    assert!(disable_cmd.contains("reg delete"));
    assert!(disable_cmd.contains(REGISTRY_VALUE_NAME));

    let query_cmd = mgr.generate_query_command();
    assert!(query_cmd.contains("reg query"));

    let args = vec!["--startup".to_string(), "--splash".to_string()];
    let opts = StartupOptions::from_args(&args);
    assert!(opts.is_system_startup);
    assert!(opts.should_show_splash_screen());

    let silent_args = vec!["--startup".to_string(), "--no-splash".to_string()];
    let silent_opts = StartupOptions::from_args(&silent_args);
    assert!(silent_opts.is_system_startup);
    assert!(!silent_opts.should_show_splash_screen());
}

#[test]
fn test_preloaded_fonts_catalog() {
    let fonts = get_preloaded_fonts();
    assert_eq!(fonts.len(), 10);

    // Verify SutonnyMJ is marked as ANSI
    let sutonny = fonts
        .iter()
        .find(|f| f.font_name == "SutonnyMJ")
        .expect("SutonnyMJ present");
    assert!(sutonny.is_ansi);
    assert!(!sutonny.is_unicode);

    // Verify Nikosh is marked as Unicode
    let nikosh = fonts
        .iter()
        .find(|f| f.font_name == "Nikosh")
        .expect("Nikosh present");
    assert!(nikosh.is_unicode);
    assert!(!nikosh.is_ansi);

    // Verify SumiBrush is marked as Unicode
    let sumibrush = fonts
        .iter()
        .find(|f| f.filename == "SumiBrush-Regular.ttf")
        .expect("SumiBrush present");
    assert!(sumibrush.is_unicode);
    assert!(!sumibrush.is_ansi);

    // Verify PowerShell script generation includes all fonts
    let ps_user = bornomala_engine::conveniences::fonts::generate_powershell_font_installer(
        "C:\\Fonts",
        FontInstallScope::CurrentUser,
    );
    assert!(ps_user.contains("Nikosh.ttf"));
    assert!(ps_user.contains("SutonnyMJ Regular.ttf"));
    assert!(ps_user.contains("SumiBrush-Regular.ttf"));
    assert!(ps_user.contains("SumiBrush-Bold.ttf"));
    assert!(ps_user.contains("HKCU:\\Software\\Microsoft\\Windows NT\\CurrentVersion\\Fonts"));
}

#[test]
fn test_mode_toggle_hotkeys_return_to_default_pass_through() {
    let mut engine = BornomalaEngine::new(InputScheme::PassThrough);
    assert_eq!(engine.active_scheme(), InputScheme::PassThrough);

    // 1. Press Ctrl+Alt+V from default English -> switches to Classic Unicode
    let key_ctrl_alt_v = KeyEvent::new_down(86, Some('v'), false, true, true);
    let action1 = engine.process_key(&key_ctrl_alt_v);
    assert!(action1.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::ClassicUnicode);

    // 2. Press Ctrl+Alt+V again -> switches back to default English (PassThrough)
    let action2 = engine.process_key(&key_ctrl_alt_v);
    assert!(action2.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::PassThrough);

    // 3. Press Ctrl+Alt+B from default English -> switches to Classic ANSI (Bijoy)
    let key_ctrl_alt_b = KeyEvent::new_down(66, Some('b'), false, true, true);
    let action3 = engine.process_key(&key_ctrl_alt_b);
    assert!(action3.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::ClassicAnsi);

    // 4. Press Ctrl+Alt+B again -> switches back to default English (PassThrough)
    let action4 = engine.process_key(&key_ctrl_alt_b);
    assert!(action4.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::PassThrough);

    // 5. Press F12 from default English -> switches to Phonetic
    let key_f12 = KeyEvent::new_down(123, None, false, false, false);
    let action5 = engine.process_key(&key_f12);
    assert!(action5.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::Phonetic);

    // 6. Press F12 again -> switches back to default English (PassThrough)
    let action6 = engine.process_key(&key_f12);
    assert!(action6.consumed);
    assert_eq!(engine.active_scheme(), InputScheme::PassThrough);
}

#[test]
fn test_spellcheck_repair_and_juktoborno_end_to_end() {
    use bornomala_engine::{
        filter_juktobornos, filter_symbols, format_key_sequence_for_layout, symbol_palette,
        BanglaConverter, BanglaSpellchecker, LayoutRegistry, SymbolCategory, TextEncodingSource,
    };

    // 1. Offline Bangla spellchecker
    let checker = BanglaSpellchecker::new();
    let report = checker.check_text("আমার সোনার বাংলা মানুষগুলো পরিক্ষা", 5);
    assert_eq!(report.total_bangla_words, 5);
    assert!(report.misspelled.iter().any(|m| m.word == "পরিক্ষা"));
    let (fixed, cnt) = checker.fix_text_inline("পরিক্ষা").expect("should fix");
    assert_eq!(cnt, 1);
    assert_eq!(fixed, "পরীক্ষা");

    // 2. Mojibake & Broken Encoding Doctor
    let conv = BanglaConverter::new();
    let broken_pdf = "\u{09BF}\u{0995}\u{09A4}\u{09BE}\u{09AC} \u{0995}\u{09C7}\u{09BE} \u{09A1}\u{09BC}";
    let repaired = conv.detect_and_repair_text(broken_pdf);
    assert_eq!(repaired.source, TextEncodingSource::UnicodeRepaired);
    assert_eq!(repaired.output, "কিতাব কো ড়");

    let bijoy = conv.detect_and_repair_text("Avgvi †mvbvi evsjv");
    assert_eq!(bijoy.source, TextEncodingSource::SutonnyAnsi);
    assert_eq!(bijoy.output, "আমার সোনার বাংলা");

    // 3. Juktoborno key-finder & symbol palette
    let layouts = LayoutRegistry::available_unicode_layouts();
    let unijoy = layouts.iter().find(|l| l.metadata.id == "unijoy").unwrap();
    let juk_hits = filter_juktobornos("ক্ষ");
    assert!(!juk_hits.is_empty());
    assert_eq!(format_key_sequence_for_layout(unijoy, "ক্ষ"), "J + G + Shift+N");
    assert!(symbol_palette().len() >= 30);
    assert!(!filter_symbols(Some(SymbolCategory::Math), "multiply").is_empty());
}
