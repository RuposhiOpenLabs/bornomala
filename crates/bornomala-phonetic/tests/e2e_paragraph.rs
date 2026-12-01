use bornomala_engine::{BornomalaEngine, InputScheme, KeyEvent, TextEdit};

#[test]
fn test_e2e_full_paragraph_typing() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    // Paragraph to type in Roman Banglish:
    // "amader desher nam bangladesh. ami banglay gan gai. amar sonar bangla, ami tomay bhalobashi."
    let words_and_expected = [
        ("amader", "আমাদের"),
        ("desher", "দেশের"),
        ("nam", "নাম"),
        ("bangladesh", "বাংলাদেশ"),
        ("ami", "আমি"),
        ("banglay", "বাংলায়"),
        ("gan", "গান"),
        ("gai", "গাই"),
        ("amar", "আমার"),
        ("sonar", "সোনার"),
        ("bangla", "বাংলা"),
        ("ami", "আমি"),
        ("tOmay", "তোমায়"),
        ("bhalObashi", "ভালোবাসি"),
    ];

    let mut full_output = String::new();

    for (roman, _expected) in words_and_expected {
        for ch in roman.chars() {
            let ev = KeyEvent::new_down(ch as u32, Some(ch), ch.is_uppercase(), false, false);
            let action = engine.process_key(&ev);
            assert!(action.consumed);
            assert!(action.composition.is_some());
        }

        // Commit word with Space
        let space_ev = KeyEvent::new_down(32, Some(' '), false, false, false);
        let commit_act = engine.process_key(&space_ev);
        assert!(commit_act.consumed);

        for edit in commit_act.edits {
            if let TextEdit::ReplaceLast { text, .. } = edit {
                full_output.push_str(&text);
            }
        }
    }

    assert_eq!(
        full_output,
        "আমাদের দেশের নাম বাংলাদেশ আমি বাংলায় গান গাই আমার সোনার বাংলা আমি তোমায় ভালোবাসি "
    );
}

#[test]
fn test_e2e_mixed_bangla_english_and_punctuation() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    // 1. Currency $500 -> ৳৫০০
    for ch in "$500".chars() {
        let ev = KeyEvent::new_down(ch as u32, Some(ch), false, false, false);
        engine.process_key(&ev);
    }
    let space_ev = KeyEvent::new_down(32, Some(' '), false, false, false);
    let act = engine.process_key(&space_ev);
    assert_eq!(
        act.edits,
        vec![TextEdit::ReplaceLast {
            count: 4,
            text: "৳৫০০ ".to_string()
        }]
    );

    // 2. Dāṛi '.' -> '।' (displays live preview '।')
    let dari_ev = KeyEvent::new_down(0xBE, Some('.'), false, false, false);
    let dari_act = engine.process_key(&dari_ev);
    assert_eq!(
        dari_act.edits,
        vec![TextEdit::ReplaceLast {
            count: 0,
            text: "।".to_string()
        }]
    );

    // 3. Double Dāṛi '..' -> '।।'
    engine.reset_all_states();
    for ch in "..".chars() {
        let ev = KeyEvent::new_down(0xBE, Some(ch), false, false, false);
        engine.process_key(&ev);
    }
    let space_ev2 = KeyEvent::new_down(32, Some(' '), false, false, false);
    let act2 = engine.process_key(&space_ev2);
    assert_eq!(
        act2.edits,
        vec![TextEdit::ReplaceLast {
            count: 2,
            text: "।। ".to_string()
        }]
    );
}

#[test]
fn test_e2e_undo_backspace_middle_of_composition() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    // Type "ban"
    for ch in "ban".chars() {
        let ev = KeyEvent::new_down(ch as u32, Some(ch), false, false, false);
        engine.process_key(&ev);
    }
    assert_eq!(engine.phonetic_engine().roman_buffer(), "ban");

    // Backspace twice -> should leave "b"
    let bs_ev = KeyEvent::new_down(8, None, false, false, false);
    engine.process_key(&bs_ev);
    engine.process_key(&bs_ev);
    assert_eq!(engine.phonetic_engine().roman_buffer(), "b");

    // Now type "harot" -> "bharot" -> "ভারত"
    for ch in "harot".chars() {
        let ev = KeyEvent::new_down(ch as u32, Some(ch), false, false, false);
        engine.process_key(&ev);
    }
    assert_eq!(engine.phonetic_engine().roman_buffer(), "bharot");

    let space_ev = KeyEvent::new_down(32, Some(' '), false, false, false);
    let act = engine.process_key(&space_ev);
    assert_eq!(
        act.edits,
        vec![TextEdit::ReplaceLast {
            count: 4,
            text: "ভারত ".to_string()
        }]
    );
}

#[test]
fn test_e2e_escape_cancellation() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    for ch in "kormo".chars() {
        let ev = KeyEvent::new_down(ch as u32, Some(ch), false, false, false);
        engine.process_key(&ev);
    }
    assert_eq!(engine.phonetic_engine().roman_buffer(), "kormo");

    // Press Escape
    let esc_ev = KeyEvent::new_down(27, None, false, false, false);
    let act = engine.process_key(&esc_ev);
    assert!(act.consumed);
    assert_eq!(engine.phonetic_engine().roman_buffer(), "");
}

#[test]
fn test_e2e_numbers_punctuation_and_shortcuts() {
    let mut engine = BornomalaEngine::new(InputScheme::Phonetic);

    let type_str = |eng: &mut BornomalaEngine, buf: &mut String, s: &str| {
        for ch in s.chars() {
            let vk = match ch {
                ' ' => 0x20,
                '.' => 0xBE,
                ';' => 0xBA,
                _ => ch.to_ascii_uppercase() as u32,
            };
            let ev = KeyEvent::new_down(vk, Some(ch), ch.is_uppercase(), false, false);
            let act = eng.process_key(&ev);
            if !act.consumed && act.edits == vec![TextEdit::PassThrough] {
                buf.push(ch);
            } else {
                for edit in act.edits {
                    match edit {
                        TextEdit::Insert(t) => buf.push_str(&t),
                        TextEdit::ReplaceLast { count, text } => {
                            for _ in 0..count {
                                buf.pop();
                            }
                            buf.push_str(&text);
                        }
                        TextEdit::DeleteBack(count) => {
                            for _ in 0..count {
                                buf.pop();
                            }
                        }
                        TextEdit::PassThrough => {}
                    }
                }
            }
        }
    };

    // 1. Multi-digit numbers must NOT select candidates
    let mut doc = String::new();
    type_str(&mut engine, &mut doc, "1 11 21 1971 2026 ");
    assert_eq!(doc, "১ ১১ ২১ ১৯৭১ ২০২৬ ");

    // 2. Trailing Dari (.) and literal dot (.) preservation on dictionary words
    doc.clear();
    type_str(&mut engine, &mut doc, "ami. ami.. ami... ");
    assert_eq!(doc, "আমি। আমি।। আমি... ");

    // 3. Custom TextExpander inside active phonetic composition ("bng" -> "বন" (2 chars) -> "বাংলাদেশ")
    let mut cfg = bornomala_engine::AppConfig::default();
    engine.apply_config(&cfg);
    doc.clear();
    type_str(&mut engine, &mut doc, "bng");
    assert_eq!(doc, "বাংলাদেশ");
    assert_eq!(engine.phonetic_engine().roman_buffer(), "");

    // 4. Built-in snippet ";sub" starting with pass-through ';'
    doc.clear();
    type_str(&mut engine, &mut doc, ";sub");
    assert_eq!(doc, "বিষয়: ");

    // 5. Shortcut chord Ctrl+A while suggestion box is open preserves text & clears buffer
    doc.clear();
    type_str(&mut engine, &mut doc, "ami");
    assert_eq!(doc, "আমি");
    assert_eq!(engine.phonetic_engine().roman_buffer(), "ami");
    let ctrl_a = engine.process_key(&KeyEvent::new_down(0x41, Some('a'), false, true, false));
    assert!(!ctrl_a.consumed);
    assert_eq!(engine.phonetic_engine().roman_buffer(), "");
    assert_eq!(doc, "আমি");

    // 6. Auto-dari toggle off preserves literal period
    cfg.auto_dari = false;
    engine.apply_config(&cfg);
    doc.clear();
    type_str(&mut engine, &mut doc, "ami. ");
    assert_eq!(doc, "আমি. ");
}
