use chimera::phonetics::arabic::{self, ArabicDialect};
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::{PlanOptions, plan_utterance};
use chimera::phonetics::sing::{NoteOnOptions, SongOptions, SungNote, plan_note_on, plan_song};
use chimera::phonetics::syllables::{FrontEnd, Lang, lyrics_in_with_dialect};
use chimera::{anatomy::human::ArticKey, control::score::ControlKey};

fn ipa(segs: &[chimera::phonetics::Segment]) -> Vec<&str> {
    segs.iter().map(|s| s.ipa.as_str()).collect()
}

#[test]
fn tashkeel_sets_short_vowels_and_sukun_blocks_inference() {
    assert_eq!(
        ipa(&arabic::word_segments("كَتَبَ", ArabicDialect::Msa)),
        ["k", "a", "t", "a", "b", "a"]
    );
    assert_eq!(
        ipa(&arabic::word_segments("مُدْرِس", ArabicDialect::Msa)),
        ["m", "u", "d", "ɾ", "i", "s"]
    );
    assert_eq!(
        ipa(&arabic::word_segments("اِسْمِي", ArabicDialect::Msa)),
        ["i", "s", "m", "i"]
    );
}

#[test]
fn alif_lengthens_the_vowel_and_shadda_lengthens_its_consonant() {
    let salaam = arabic::word_segments("سَلَام", ArabicDialect::Msa);
    assert_eq!(ipa(&salaam), ["s", "a", "l", "a", "m"]);
    assert_eq!(salaam[3].dur, Some(0.18));

    let shadda = arabic::word_segments("مُدَرِّس", ArabicDialect::Msa);
    assert_eq!(
        shadda.iter().find(|s| s.ipa == "ɾ").unwrap().dur,
        Some(0.24)
    );

    let sun = arabic::word_segments("الشَّمْس", ArabicDialect::Msa);
    assert_eq!(sun.iter().find(|s| s.ipa == "ʃ").unwrap().dur, Some(0.24));
}

#[test]
fn partial_vocalization_keeps_the_unmarked_vowel_fallback() {
    assert_eq!(
        ipa(&arabic::word_segments("مَدّ", ArabicDialect::Msa)),
        ["m", "a", "d"]
    );
}

#[test]
fn dagger_alif_and_tanwin_are_realized_as_vowels_and_final_n() {
    let haadha = arabic::word_segments("هٰذَا", ArabicDialect::Msa);
    assert!(haadha.iter().any(|s| s.ipa == "a" && s.dur == Some(0.18)));

    let kitaaban = arabic::word_segments("كِتَابًا", ArabicDialect::Msa);
    assert_eq!(kitaaban.last().unwrap().ipa, "n");
}

#[test]
fn dialect_changes_arabic_phonology_without_changing_script_routing() {
    assert_eq!(
        ipa(&arabic::word_segments("جْقْ", ArabicDialect::Msa)),
        ["dʒ", "q"]
    );
    assert_eq!(
        ipa(&arabic::word_segments("جْقْ", ArabicDialect::Egyptian)),
        ["g", "ʔ"]
    );

    let g2p = EnglishG2P::new();
    let syllables = lyrics_in_with_dialect("كَتَبَ hello", &g2p, &MandarinLexicon::new(), Lang::Ar, ArabicDialect::Egyptian);
    assert!(
        syllables
            .iter()
            .any(|s| s.text.contains('ك') || s.text.contains('ت'))
    );
    assert!(
        syllables
            .iter()
            .any(|s| s.onset.first().is_some_and(|x| x.ipa == "h"))
    );
}

#[test]
fn arabic_lyrics_keep_syllables_on_written_letter_boundaries() {
    let syllables = lyrics_in_with_dialect(
        "أنا اسمي الفاروق",
        &EnglishG2P::new(),
        &MandarinLexicon::new(),
        Lang::Ar,
        ArabicDialect::Egyptian,
    );
    let spelling: Vec<&str> = syllables.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(spelling, ["أ", "نا", "اس", "مي", "ال", "فا", "روق"]);

    let marked = lyrics_in_with_dialect("كَتَبَ", &EnglishG2P::new(), &MandarinLexicon::new(), Lang::Ar, ArabicDialect::Msa);
    let spelling: Vec<&str> = marked.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(spelling, ["كَ", "تَ", "بَ"]);
}

#[test]
fn emphatic_letters_keep_a_separate_retracted_tongue_articulation() {
    assert_eq!(
        ipa(&arabic::word_segments("صَطَضَظَ", ArabicDialect::Msa)),
        ["sˤ", "a", "tˤ", "a", "dˤ", "a", "ðˤ", "a"]
    );
    for symbol in ["sˤ", "tˤ", "dˤ", "ðˤ"] {
        assert!(
            chimera::phonetics::inventory::phoneme(symbol, chimera::anatomy::human::BodyMix::MALE)
                .is_some()
        );
    }
    assert_eq!(
        ipa(&chimera::phonetics::ipa::tokenize_ipa("sˤ tˤ")),
        ["sˤ", "tˤ"]
    );
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("sˤa")), ["sˤ", "a"]);
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s ˤa")), ["s", "a"]);
    assert!(chimera::phonetics::ipa::skipped_ipa("sˤ").is_empty());
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s\tˤa")), ["s", "a"]);
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s\u{00a0}ˤa")), ["s", "a"]);
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s\u{feff}ˤa")), ["s", "a"]);
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s/ˤa")), ["s", "a"]);
    assert_eq!(ipa(&chimera::phonetics::ipa::tokenize_ipa("s\tˈˤa")), ["s", "a"]);
}

#[test]
fn emphatics_retract_the_tongue_body_in_adjacent_arabic_vowels() {
    let segments = arabic::word_segments("صَسَ", ArabicDialect::Msa);
    assert_eq!(
        segments
            .iter()
            .filter(|s| s.pharyngealized == Some(true))
            .map(|s| s.ipa.as_str())
            .collect::<Vec<_>>(),
        ["a"]
    );

    let plain = arabic::word_segments("سَسَ", ArabicDialect::Msa);
    let options = PlanOptions::default();
    let plain_plan = plan_utterance(&plain, &options);
    let emphatic_plan = plan_utterance(&segments, &options);
    let first_vowel_root = |plan: &chimera::phonetics::Plan| {
        plan.gestures
            .iter()
            .find(|g| g.label_str() == "a")
            .and_then(|g| g.targets.get(ControlKey::Artic(ArticKey::Root)))
            .unwrap()
    };
    assert!(first_vowel_root(&emphatic_plan) < first_vowel_root(&plain_plan));
}

#[test]
fn arabic_tts_preserves_question_punctuation_and_mixed_english_words() {
    let phrases = arabic::text_to_phrases("كَتَبَ؟ hello.", &EnglishG2P::new(), ArabicDialect::Msa);
    assert_eq!(phrases.len(), 2);
    assert_eq!(
        phrases[0].intonation,
        chimera::phonetics::Intonation::Question
    );
    assert_eq!(phrases[0].words, ["كَتَبَ"]);
    assert_eq!(phrases[1].words, ["hello"]);
    assert!(phrases[0].segments.iter().any(|s| s.ipa == "a"));
    let mixed = arabic::text_to_phrases("hello 12 I’m مَرْحَبًا", &EnglishG2P::new(), ArabicDialect::Msa);
    let words: Vec<String> = mixed.into_iter().flat_map(|p| p.words).collect();
    assert!(words.iter().any(|w| w == "twelve"));
    assert!(words.iter().any(|w| w == "i'm"));
    let lyric_syllables = lyrics_in_with_dialect("مَرْحَبًا، كَيْفَ حَالُكَ؟", &EnglishG2P::new(), &MandarinLexicon::new(), Lang::Ar, ArabicDialect::Msa);
    assert_eq!(lyric_syllables.iter().filter(|s| s.phrase_end).count(), 2);
    let english = EnglishG2P::new().to_phrases("hello 12 I’m\ngot it");
    let arabic = arabic::text_to_phrases("hello 12 I’m\ngot it", &EnglishG2P::new(), ArabicDialect::Msa);
    assert_eq!(arabic.iter().flat_map(|p| p.segments.iter().map(|s| s.ipa.as_str())).collect::<Vec<_>>(), english.iter().flat_map(|p| p.segments.iter().map(|s| s.ipa.as_str())).collect::<Vec<_>>());
}

#[test]
fn marked_waw_and_ordinary_alif_lam_keep_their_phones() {
    assert_eq!(ipa(&arabic::word_segments("\u{642}\u{64f}\u{648}\u{64e}\u{651}\u{629}\u{64c}", ArabicDialect::Msa)), ["q", "u", "w", "a", "t", "u", "n"]);
    assert_eq!(ipa(&arabic::word_segments("\u{627}\u{650}\u{644}\u{0652}\u{62a}\u{64e}\u{642}\u{64e}\u{649}", ArabicDialect::Msa)), ["i", "l", "t", "a", "q", "a"]);
}

#[test]
fn singing_keeps_pharyngealized_arabic_vowels() {
    let syl = arabic::ArabicFrontEnd(ArabicDialect::Msa).word("\u{635}\u{64e}")[0].clone();
    assert_eq!(syl.nucleus.pharyngealized, Some(true));
    let song = plan_song(&[SungNote { midi: 60.0, beats: 1.0, syl: syl.clone() }], &SongOptions { body: "male".into(), bpm: 90.0, t0: 0.5, vibrato: 0.0, ..Default::default() });
    assert!(song.gestures.iter().any(|g| g.targets.get(ControlKey::Artic(ArticKey::Root)).is_some()));
    let live = plan_note_on(&syl, 60.0, &NoteOnOptions { body: "male".into(), vibrato: 0.0, tag: 1.0, legato_from: None });
    assert!(live.iter().any(|g| g.targets.get(ControlKey::Artic(ArticKey::Root)).is_some()));
}

#[test]
fn ordinary_alif_lam_is_not_assimilated() {
    for word in ["\u{0642}\u{064e}\u{0627}\u{0644}\u{064e}\u{062a}\u{0652}",
        "\u{062e}\u{064e}\u{0627}\u{0644}\u{0650}\u{062f}",
        "\u{0648}\u{064e}\u{0627}\u{0644}\u{0650}\u{062f}"] {
        assert!(ipa(&arabic::word_segments(word, ArabicDialect::Msa)).contains(&"l"));
    }
}

#[test]
fn ta_marbuta_is_short_in_pause_and_at_before_case_vowel() {
    let pause_segments = arabic::word_segments("\u{0645}\u{064e}\u{062f}\u{0631}\u{064e}\u{0633}\u{064e}\u{0629}", ArabicDialect::Msa);
    let pause = ipa(&pause_segments);
    assert_eq!(pause.last(), Some(&"a"));
    assert_eq!(pause.iter().filter(|p| matches!(**p, "a" | "i" | "u")).count(), 3);
    assert!(!arabic::word_segments("\u{0645}\u{064e}\u{062f}\u{0631}\u{064e}\u{0633}\u{064e}\u{0629}", ArabicDialect::Msa).iter().any(|s| s.dur == Some(0.18)));
    let case_segments = arabic::word_segments("\u{0645}\u{064e}\u{062f}\u{0631}\u{064e}\u{0633}\u{064e}\u{0629}\u{064f}", ArabicDialect::Msa);
    let case_form = ipa(&case_segments);
    assert!(case_form.windows(2).any(|pair| pair == ["t", "u"]));
}

#[test]
fn arabic_stress_and_onsets_follow_msa_rules() {
    let kataba = arabic::word_segments("\u{0643}\u{064e}\u{062a}\u{064e}\u{0628}\u{064e}", ArabicDialect::Msa);
    assert_eq!(kataba.iter().position(|s| s.stress == Some(1)), Some(1));
    let maktab = chimera::phonetics::arabic::ArabicFrontEnd(ArabicDialect::Msa)
        .word("\u{0645}\u{064e}\u{0643}\u{0652}\u{062a}\u{064e}\u{0628}");
    assert_eq!(maktab.len(), 2);
    assert_eq!(maktab[0].coda.last().map(|s| s.ipa.as_str()), Some("k"));
}

#[test]
fn common_unvocalized_glides_and_plural_waw_have_vowels() {
    assert_eq!(ipa(&arabic::word_segments("\u{0641}\u{064A}", ArabicDialect::Msa)), ["f", "i"]);
    assert_eq!(ipa(&arabic::word_segments("\u{0628}\u{064A}\u{062A}", ArabicDialect::Msa)), ["b", "a", "j", "t"]);
    assert_eq!(ipa(&arabic::word_segments("\u{0643}\u{064A}\u{0641}", ArabicDialect::Msa)), ["k", "a", "j", "f"]);
    let plural = arabic::word_segments("\u{0643}\u{064E}\u{062A}\u{064E}\u{0628}\u{064F}\u{0648}\u{0627}", ArabicDialect::Msa);
    assert_eq!(plural.iter().filter(|s| s.ipa == "a" || s.ipa == "u" || s.ipa == "i").count(), 3);
}

#[test]
fn article_is_shared_by_lam_and_sun_assimilation() {
    for word in ["\u{0627}\u{0644}\u{0634}\u{064E}\u{0651}\u{0645}\u{0652}\u{0633}", "\u{0671}\u{0644}\u{0634}\u{0651}\u{0645}\u{0652}\u{0633}", "\u{0648}\u{064E}\u{0627}\u{0644}\u{0634}\u{0651}\u{0645}\u{0652}\u{0633}"] {
        let segments = arabic::word_segments(word, ArabicDialect::Msa);
        let phones = ipa(&segments);
        assert!(!phones.contains(&"l"), "article lām remained in {word:?}: {phones:?}");
        assert!(phones.iter().any(|p| *p == "ʃ"));
    }
}

#[test]
fn arabic_normalization_keeps_hamza_madda_and_lam_alif() {
    assert!(ipa(&arabic::word_segments("\u{0633}\u{064E}\u{0627}\u{0654}\u{064E}\u{0644}\u{064E}", ArabicDialect::Msa)).contains(&"ʔ"));
    assert!(ipa(&arabic::word_segments("\u{0627}\u{0653}\u{0643}\u{064F}\u{0644}\u{064F}", ArabicDialect::Msa)).contains(&"ʔ"));
    assert!(!arabic::word_segments("\u{FEFB}", ArabicDialect::Msa).is_empty());
}

#[test]
fn arabic_spelling_labels_follow_syllable_boundaries() {
    let syllables = lyrics_in_with_dialect("\u{0623}\u{064E}\u{0646}\u{0652}\u{062A}\u{064E}", &EnglishG2P::new(), &MandarinLexicon::new(), Lang::Ar, ArabicDialect::Msa);
    let spelling: Vec<&str> = syllables.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(spelling, ["أَنْ", "تَ"]);
}

#[test]
fn arabic_digits_use_the_same_number_rule_as_ascii_digits() {
    let phrases = arabic::text_to_phrases("\u{0643}\u{062A}\u{0627}\u{0628} \u{0661}\u{0662}", &EnglishG2P::new(), ArabicDialect::Msa);
    let words: Vec<String> = phrases.into_iter().flat_map(|p| p.words).collect();
    assert!(words.iter().any(|w| w == "twelve"));
}

// ------------------------------------------------------------------------------------------
// One parse per word: every letter and vowel mark reads, and Speak and Sing agree.
// One test per rule in docs/arabic.md; each bug it fixed is kept as a case.

/// A word as Speak says it: ˈ before the stressed vowel, ː after a long vowel or a doubled
/// consonant.
fn said_in(word: &str, dialect: ArabicDialect) -> String {
    arabic::word_segments(word, dialect)
        .iter()
        .map(|s| {
            let stress = if s.stress == Some(1) { "ˈ" } else { "" };
            let long = if s.dur == Some(0.18) || s.dur == Some(0.24) { "ː" } else { "" };
            format!("{stress}{}{long}", s.ipa)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn said(word: &str) -> String {
    said_in(word, ArabicDialect::Msa)
}

/// A word as Sing splits it: each note's letters and its `[onset|nucleus|coda]`.
fn sung(word: &str) -> String {
    let join = |v: &[chimera::phonetics::Segment]| v.iter().map(|s| s.ipa.as_str()).collect::<String>();
    arabic::ArabicFrontEnd(ArabicDialect::Msa)
        .word(word)
        .iter()
        .map(|s| format!("{}[{}|{}|{}]", s.text, join(&s.onset), s.nucleus.ipa, join(&s.coda)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn sung_line(line: &str) -> Vec<chimera::phonetics::Syllable> {
    lyrics_in_with_dialect(line, &EnglishG2P::new(), &MandarinLexicon::new(), Lang::Ar, ArabicDialect::Msa)
}

#[test]
fn a_sun_letter_is_doubled_after_the_article_and_nowhere_else() {
    // every word that began with a sun letter had its first consonant doubled (240 ms)
    assert_eq!(said("سَلَام"), "s a l ˈaː m");
    assert_eq!(said("ذَهَبَ"), "ð ˈa h a b a");
    assert_eq!(said("نَبِيٌّ"), "n a b ˈi jː u n");
    assert_eq!(said("طَالِبٌ"), "tˤ ˈaː l i b u n");
    assert_eq!(said("الشَّمْسُ"), "a ʃː ˈa m s u");
    assert_eq!(said("النَّاسُ"), "a nː ˈaː s u");
    // with the fatḥa some writers put on the article's alif
    assert_eq!(said("اَلشَّمْسُ"), "a ʃː ˈa m s u");
    // a moon letter keeps the lām
    assert_eq!(said("الْقَمَرُ"), "a l q ˈa m a ɾ u");
    // unless it is written doubled after a bare lām, as Cairo says الجَّمَل (it read [alggamal])
    assert_eq!(said_in("الجَّمَل", ArabicDialect::Egyptian), "a gː ˈa m a l");
    assert_eq!(said_in("الْجَمَل", ArabicDialect::Egyptian), "a l g ˈa m a l");
}

#[test]
fn stress_is_a_superheavy_last_syllable_else_a_heavy_penult_else_the_antepenult() {
    // a last syllable closed by one consonant is not superheavy: tanwīn never took the stress
    assert_eq!(said("كَتَبَتْ"), "k ˈa t a b a t");
    assert_eq!(said("كِتَابٌ"), "k i t ˈaː b u n");
    assert_eq!(said("مَكْتَبٌ"), "m ˈa k t a b u n");
    assert_eq!(said("مَكْتَب"), "m ˈa k t a b");
    // nor is a last open syllable with a long vowel
    assert_eq!(said("مُسْتَشْفَى"), "m u s t ˈa ʃ f aː");
    assert_eq!(said("عَلَى"), "ʕ ˈa l aː");
    // superheavy: a long vowel and a consonant, or two consonants
    assert_eq!(said("كِتَاب"), "k i t ˈaː b");
    assert_eq!(said("قَلْب"), "q ˈa l b");
    assert_eq!(said("حُبّ"), "ħ ˈu bː");
    // a penult closed by a doubled consonant is heavy
    assert_eq!(said("يُحِبُّ"), "j u ħ ˈi bː u");
    assert_eq!(said("مُحَمَّدٌ"), "m u ħ ˈa mː a d u n");
    // light penult: the antepenult
    assert_eq!(said("كَتَبَ"), "k ˈa t a b a");
    assert_eq!(said("الْقَمَرُ"), "a l q ˈa m a ɾ u");
    // the article and the particles before it are never stressed
    assert_eq!(said("الْوَلَد"), "a l w ˈa l a d");
    assert_eq!(said("بِالْقَلَم"), "b i l q ˈa l a m");
}

#[test]
fn a_bare_alif_that_starts_a_marked_word_is_hamzat_al_wasl() {
    // it read as a long ā (اسْتَمَعَ was [aːstamaʕa]), and with only a sukūn in the word as nothing
    assert_eq!(said("اسْتَمَعَ"), "i s t ˈa m a ʕ a");
    assert_eq!(said("ابْنٌ"), "ˈi b n u n");
    assert_eq!(said("اسْمٌ"), "ˈi s m u n");
    assert_eq!(said("اسْم"), "ˈi s m");
    assert_eq!(said("انْتِظَار"), "i n t i ðˤ ˈaː ɾ");
    // /u/ when the verb's stem vowel is /u/, but not from a noun's case vowel
    assert_eq!(said("اكْتُبْ"), "ˈu k t u b");
    assert_eq!(said("اسْتُخْرِجَ"), "u s t ˈu x ɾ i dʒ a");
    assert_eq!(said("اسْمُهُ"), "ˈi s m u h u");
    // a lām with a sukūn before a sun letter is the word's own, not the article's
    assert_eq!(said("الْتَقَى"), "ˈi l t a q aː");
    // inside a word it is not said at all: after a particle, and after the article's lām
    assert_eq!(said("بِاسْمِ"), "b ˈi s m i");
    assert_eq!(said("فَاسْتَمَعَ"), "f a s t ˈa m a ʕ a");
    assert_eq!(said("الِاسْمُ"), "a l ˈi s m u");
    assert_eq!(said("وَٱلشَّمْسِ"), "w a ʃː ˈa m s i");
    // but only where a word can start: elsewhere an alif before a sukūn is a long ā
    assert_eq!(said("مَارْس"), "m ˈaː ɾ s");
    assert_eq!(said("يَاسْمِين"), "j aː s m ˈiː n");
}

#[test]
fn a_particle_before_the_article_takes_its_alif() {
    // وَالْقَمَرِ was [waːlqamari], بِالْبَيْتِ [bi.aːl.baj.ti] with a syllable too many
    assert_eq!(said("وَالْقَمَرِ"), "w a l q ˈa m a ɾ i");
    assert_eq!(said("بِالْبَيْتِ"), "b i l b ˈa j t i");
    assert_eq!(said("كَالْقَمَرِ"), "k a l q ˈa m a ɾ i");
    assert_eq!(said("وَبِالشَّمْسِ"), "w a b i ʃː ˈa m s i");
    // after لِ the alif isn't written; the lām still gives way to a sun letter
    assert_eq!(said("لِلْبَيْتِ"), "l i l b ˈa j t i");
    assert_eq!(said("لِلشَّمْسِ"), "l i ʃː ˈa m s i");
    assert_eq!(said("لِلنَّاسِ"), "l i nː ˈaː s i");
    // one doubled lām is the article's and the word's own
    assert_eq!(said("الَّذِي"), "a lː ˈa ð iː");
    assert_eq!(said("كَالَّذِي"), "k a lː ˈa ð iː");
    assert_eq!(said("اللَّيْلُ"), "a lː ˈa j l u");
    // a word that only looks like it keeps its long ā and its lām
    assert_eq!(said("وَالِد"), "w ˈaː l i d");
    assert_eq!(said("بَالِغ"), "b ˈaː l i ɣ");
    // with no marks: the article's lām has no vowel, and the particle has its own
    assert_eq!(said("القمر"), "a l q ˈa m a ɾ");
    assert_eq!(said("البيت"), "a l b ˈa j t");
    assert_eq!(said("الشمس"), "a ʃː ˈa m a s");
    assert_eq!(said("والقمر"), "w a l q ˈa m a ɾ");
    assert_eq!(said("بالقلم"), "b i l q ˈa l a m");
    assert_eq!(said("للناس"), "l i nː ˈaː s");
    assert_eq!(said("للبيت"), "l i l b ˈa j t");
}

#[test]
fn an_alif_after_a_waw_is_long_unless_it_is_the_plural_ending() {
    // every alif after a wāw was dropped: وَاحِد [waħid], and جواب، هواء had no vowel at all
    assert_eq!(said("وَاحِدٌ"), "w ˈaː ħ i d u n");
    assert_eq!(said("جَوَابٌ"), "dʒ a w ˈaː b u n");
    assert_eq!(said("الْهَوَاءِ"), "a l h a w ˈaː ʔ i");
    assert_eq!(said("دَعَوَا"), "d ˈa ʕ a w aː");
    assert_eq!(said("واحد"), "w ˈaː ħ a d");
    assert_eq!(said("جواب"), "dʒ a w ˈaː b");
    // the alif after the plural wāw is the silent one
    assert_eq!(said("ذَهَبُوا"), "ð ˈa h a b uː");
    assert_eq!(said("دَعَوْا"), "d ˈa ʕ a w");
    assert_eq!(said("قالوا"), "q ˈaː l uː");
    assert_eq!(said("كتبوا"), "k ˈa t a b uː");
}

#[test]
fn hamza_reads_on_every_seat() {
    // a madda that starts a word lost its long ā (آمَنَ was [ʔmana])
    assert_eq!(said("آمَنَ"), "ʔ ˈaː m a n a");
    assert_eq!(said("آلَافٌ"), "ʔ aː l ˈaː f u n");
    assert_eq!(said("مِرْآةٌ"), "m i ɾ ʔ ˈaː t u n");
    assert_eq!(said("مُنْشَآتٌ"), "m u n ʃ a ʔ ˈaː t u n");
    // a hamza with a sukūn has no vowel (رَأْسٌ was [raʔasun])
    assert_eq!(said("رَأْسٌ"), "ɾ ˈa ʔ s u n");
    assert_eq!(said("بِئْرٌ"), "b ˈi ʔ ɾ u n");
    assert_eq!(said("مُؤْمِنٌ"), "m ˈu ʔ m i n u n");
    assert_eq!(said("سُؤَالٌ"), "s u ʔ ˈaː l u n");
    assert_eq!(said("شَيْءٌ"), "ʃ ˈa j ʔ u n");
    assert_eq!(said("مَاءٌ"), "m ˈaː ʔ u n");
    assert_eq!(said("السَّمَاءُ"), "a sː a m ˈaː ʔ u");
    // a mark on a letter that can't take it changes nothing (a madda made any letter [ʔaː])
    assert_eq!(said("سُو\u{0653}ءُ"), "s ˈuː ʔ u");
}

#[test]
fn tanwin_is_a_vowel_and_n_wherever_it_is_typed() {
    assert_eq!(said("كِتَابًا"), "k i t ˈaː b a n");
    // before alif maqṣūra it added a syllable (مُسْتَشْفًى was [mustaʃfanaː])
    assert_eq!(said("مُسْتَشْفًى"), "m u s t ˈa ʃ f a n");
    assert_eq!(said("هُدًى"), "h ˈu d a n");
    // typed on the alif, as most keyboards put it, it is the same word
    assert_eq!(said("شكراً"), said("شكرًا"));
    assert_eq!(said("عفواً"), "ʕ ˈa f w a n");
    // a tāʾ marbūṭa said /t/ has its fatḥa before it (عادةً was [ʕaːdtan])
    assert_eq!(said("عادةً"), "ʕ ˈaː d a t a n");
    assert_eq!(said("مَدْرَسَةٌ"), "m a d ɾ ˈa s a t u n");
}

#[test]
fn a_long_a_that_is_never_written_is_read() {
    // these read with a short /a/: nobody types the dagger alif they are spelled with
    assert_eq!(said("هَذَا"), "h ˈaː ð aː");
    assert_eq!(said("هَذِهِ"), "h ˈaː ð i h i");
    assert_eq!(said("ذَلِكَ"), "ð ˈaː l i k a");
    assert_eq!(said("لَكِنْ"), "l ˈaː k i n");
    assert_eq!(said("لَكِنَّهُ"), "l aː k ˈi nː a h u");
    assert_eq!(said("هَؤُلَاءِ"), "h aː ʔ u l ˈaː ʔ i");
    // typed with it, the same; and after a particle
    assert_eq!(said("هٰذَا"), said("هَذَا"));
    assert_eq!(said("وَهَذَا"), "w a h ˈaː ð aː");
    assert_eq!(said("كَذَلِكَ"), "k a ð ˈaː l i k a");
    // with no marks these words are read whole
    assert_eq!(said("هذا"), "h ˈaː ð aː");
    assert_eq!(said("هذه"), "h ˈaː ð i h i");
    assert_eq!(said("ذلك"), "ð ˈaː l i k a");
    // a letter that is written and not said
    assert_eq!(said("أُولَئِكَ"), "ʔ u l ˈaː ʔ i k a");
    assert_eq!(said("مِائَةٌ"), "m ˈi ʔ a t u n");
    assert_eq!(said("عَمْرٌو"), "ʕ ˈa m ɾ u n");
}

#[test]
fn the_name_allah_has_its_long_a_and_its_dark_lam() {
    assert_eq!(said("اللَّهُ"), "a ɫː ˈaː h u");
    assert_eq!(said("الله"), "a ɫː ˈaː h");
    assert_eq!(said("\u{FDF2}"), said("الله"));
    // light after /i/
    assert_eq!(said("لِلَّهِ"), "l i lː ˈaː h i");
    assert_eq!(said("لله"), "l i lː ˈaː h");
    // the dark lām colours its vowels, as an emphatic does
    assert!(arabic::word_segments("الله", ArabicDialect::Msa).iter().filter(|s| s.ipa == "a").all(|s| s.pharyngealized == Some(true)));
    // a word that only starts the same way is not it
    assert_eq!(said("اللَّهْو"), "a lː ˈa h w");
}

#[test]
fn waw_and_ya_are_a_vowel_or_a_consonant_by_what_is_written_around_them() {
    assert_eq!(said("يَقُولُ"), "j a q ˈuː l u");
    assert_eq!(said("طَوِيلٌ"), "tˤ a w ˈiː l u n");
    assert_eq!(said("يَوْمٌ"), "j ˈa w m u n");
    assert_eq!(said("قُوَّةٌ"), "q ˈu wː a t u n");
    // a standard marked word was taken for an unmarked one: its last yāʾ was a second vowel
    assert_eq!(said("الثَّانِي"), "a θː ˈaː n iː");
    assert_eq!(said("النَّادِي"), "a nː ˈaː d iː");
    assert_eq!(said("النَّحْو"), "a nː ˈa ħ w");
    // a sukūn written on a long vowel's letter doesn't shorten it
    assert_eq!(said("يَقُوْلُ"), said("يَقُولُ"));
    assert_eq!(said("فِيْ"), "f ˈiː");
    // a yāʾ printed without its dots
    assert_eq!(said("فِى"), "f ˈiː");
    assert_eq!(said("هِىَ"), "h ˈi j a");
    // a glide with its own vowel after a letter whose sukūn was left off
    assert_eq!(said("قَريَةٌ"), "q ˈa ɾ j a t u n");
    assert_eq!(said("دُنيَا"), "d ˈu n j aː");
}

#[test]
fn no_unmarked_word_is_left_without_a_vowel() {
    // these sang nothing: a wāw or yāʾ got no vowel, a bare alif was skipped, a lone letter had none
    for word in ["نوم", "يقول", "نور", "موسيقى", "جواب", "هواء", "دواء", "ولد", "يد", "ان", "اب", "ام", "اخ", "انا", "احمد", "و", "ف", "ب", "ل", "ك"] {
        let syllables = arabic::ArabicFrontEnd(ArabicDialect::Msa).word(word);
        assert!(!syllables.is_empty(), "{word} has no syllable");
        for s in &syllables {
            assert!(s.onset.len() <= 1, "{word}: a cluster starts {}", s.text);
        }
    }
    assert_eq!(said("يقول"), "j a q ˈuː l");
    assert_eq!(said("موسيقى"), "m uː s ˈiː q aː");
    assert_eq!(said("ولد"), "w ˈa l a d");
    assert_eq!(said("و"), "w ˈa");
    assert_eq!(said("ب"), "b ˈi");
    assert_eq!(said("ان"), "ʔ ˈa n");
    assert_eq!(said("يد"), "j ˈa d");
}

#[test]
fn an_unmarked_waw_or_ya_is_long_in_a_longer_word_and_a_diphthong_in_a_three_letter_one() {
    assert_eq!(said("جميل"), "dʒ a m ˈiː l");
    assert_eq!(said("كبير"), "k a b ˈiː ɾ");
    assert_eq!(said("حبيبي"), "ħ a b ˈiː b iː");
    assert_eq!(said("عيون"), "ʕ a j ˈuː n");
    assert_eq!(said("طويل"), "tˤ a w ˈiː l");
    assert_eq!(said("ديوان"), "d iː w ˈaː n");
    assert_eq!(said("ليل"), "l ˈa j l");
    assert_eq!(said("نوم"), "n ˈa w m");
    assert_eq!(said("الخير"), "a l x ˈa j ɾ");
    // after a vowel it closes the syllable (أو was [ʔa.uː], two notes)
    assert_eq!(said("أو"), "ʔ ˈa w");
    assert_eq!(said("أين"), "ʔ ˈa j n");
    assert_eq!(said("شاي"), "ʃ ˈaː j");
    // before a vowel's letter it is a consonant
    assert_eq!(said("حياة"), "ħ a j ˈaː");
    assert_eq!(said("إيمان"), "ʔ iː m ˈaː n");
}

#[test]
fn a_single_mark_does_not_take_the_vowel_from_the_letter_before() {
    // همَّ and ظلَّ were one syllable with a two-consonant onset, لمْ had no vowel
    assert_eq!(said("همَّ"), "h ˈa mː a");
    assert_eq!(said("ظلَّ"), "ðˤ ˈa lː a");
    assert_eq!(said("حتَّى"), "ħ ˈa tː aː");
    assert_eq!(said("جدًّا"), "dʒ ˈa dː a n");
    assert_eq!(said("كتَبَ"), "k ˈa t a b a");
    assert_eq!(said("لمْ"), "l ˈa m");
    assert_eq!(said("مكْتب"), "m ˈa k t a b");
    assert_eq!(said("معلَّم"), "m a ʕ ˈa lː a m");
    // a letter before a marked one, after a vowel, is the one whose sukūn was left off
    assert_eq!(said("مَكتَبٌ"), "m ˈa k t a b u n");
    assert_eq!(said("كَتَبتُ"), "k a t ˈa b t u");
}

#[test]
fn a_prefix_closes_the_first_syllable_of_an_unmarked_word() {
    assert_eq!(said("مدرسة"), "m ˈa d ɾ a s a");
    assert_eq!(said("مكتب"), "m ˈa k t a b");
    assert_eq!(said("يكتب"), "j ˈa k t a b");
    assert_eq!(said("أحمد"), "ʔ ˈa ħ m a d");
    assert_eq!(said("اسمي"), "ˈi s m iː");
    assert_eq!(said("استمع"), "ˈi s t a m a ʕ");
    assert_eq!(said("المدرسة"), "a l m ˈa d ɾ a s a");
    // a three-letter word has no prefix
    assert_eq!(said("كتب"), "k ˈa t a b");
    assert_eq!(said("أكل"), "ʔ ˈa k a l");
}

#[test]
fn the_commonest_unmarked_words_are_read_as_themselves() {
    for (word, reading) in [
        ("من", "m ˈi n"),
        ("في", "f ˈiː"),
        ("على", "ʕ ˈa l aː"),
        ("إلى", "ʔ ˈi l aː"),
        ("هو", "h ˈu w a"),
        ("هي", "h ˈi j a"),
        ("أنا", "ʔ ˈa n aː"),
        ("أنت", "ʔ ˈa n t a"),
        ("نحن", "n ˈa ħ n u"),
        ("ثم", "θ ˈu mː a"),
        ("كل", "k ˈu lː"),
        ("يوم", "j ˈa w m"),
        ("الذي", "a lː ˈa ð iː"),
        ("التي", "a lː ˈa t iː"),
        ("عليكم", "ʕ a l ˈa j k u m"),
        ("محمد", "m u ħ ˈa mː a d"),
        ("والدة", "w ˈaː l i d a"),
    ] {
        assert_eq!(said(word), reading, "{word}");
    }
    // after وَ or فَ
    assert_eq!(said("ومن"), "w a m ˈi n");
    assert_eq!(said("فهو"), "f a h ˈu w a");
    assert_eq!(said("والذي"), "w a lː ˈa ð iː");
    // a mark that is the table's own keeps its reading (كلّ was [kall], ثمَّ [θamma])
    assert_eq!(said("كلّ"), "k ˈu lː");
    assert_eq!(said("ثمَّ"), "θ ˈu mː a");
    assert_eq!(said("عِند"), "ʕ ˈi n d");
    // any other mark is the writer's reading, not the table's
    assert_eq!(said("مَن"), "m ˈa n");
    assert_eq!(said("إنَّ"), "ʔ ˈi nː a");
    // a hamza typed as a bare alif is the same word, and is said after a particle too (وانا was
    // [wa.a.naː], two vowels with nothing between)
    assert_eq!(said("انا"), said("أنا"));
    assert_eq!(said("الى"), said("إلى"));
    assert_eq!(said("وانا"), "w a ʔ ˈa n aː");
    assert_eq!(said("الان"), "a l ʔ ˈaː n");
    // words that only look like a particle and the article
    assert_eq!(said("والدها"), "w aː l ˈi d u h aː");
    assert_eq!(said("بالغة"), "b ˈaː l i ɣ a");
    assert_eq!(said("بالحق"), "b i l ħ ˈa q");
}

#[test]
fn letters_from_other_keyboards_and_pasted_forms_read_as_their_letters() {
    // borrowed letters were dropped, and cut the word in two
    assert_eq!(said("ڤِيتَامِين"), "v iː t aː m ˈiː n");
    assert_eq!(said("پَاپَا"), "p ˈaː p aː");
    assert_eq!(said("چَاي"), "tʃ ˈaː j");
    assert_eq!(said("گَاز"), "g ˈaː z");
    assert_eq!(said("ژَاكِيت"), "ʒ aː k ˈiː t");
    assert_eq!(said("ڨَار"), "g ˈaː ɾ");
    // the Persian keyboard's kāf and yāʾ
    assert_eq!(said("\u{06A9}تاب"), said("كتاب"));
    assert_eq!(said("عل\u{06CC}"), said("علي"));
    // presentation forms, as text copied from a PDF has them
    assert_eq!(said("\u{FEB3}\u{FEFC}\u{FEE1}"), said("سلام"));
    assert_eq!(said("\u{FEE3}\u{FEA4}\u{FEE4}\u{FEAA}"), said("محمد"));
    assert_eq!(said("ا\u{FEF7}رض"), said("الأرض"));
    assert_eq!(said("كتاب\u{FE70}"), said("كتابً"));
    // what doesn't change the sound: tatweel, joiners, direction marks, Quranic annotation
    assert_eq!(said("كـــتَـــبَ"), said("كتَبَ"));
    assert_eq!(said("كَتَ\u{200D}بَ"), said("كَتَبَ"));
    assert_eq!(said("كَتَ\u{200F}بَ"), said("كَتَبَ"));
    assert_eq!(said("كَتَ\u{06D6}بَ"), said("كَتَبَ"));
    // the sukūn of Quranic print
    assert_eq!(said("يَو\u{06E1}مٌ"), said("يَوْمٌ"));
    // in lyrics and in speech they stay one word
    for line in ["سَ\u{FEFB}م", "كَتَ\u{200D}بَ", "ڤيديو", "يَو\u{06E1}مٌ", "\u{FEB3}\u{FEFC}\u{FEE1}"] {
        assert_eq!(sung_line(line).iter().filter(|s| s.word_end).count(), 1, "{line} is cut in Sing");
        let phrases = arabic::text_to_phrases(line, &EnglishG2P::new(), ArabicDialect::Msa);
        assert_eq!(phrases.iter().map(|p| p.words.len()).sum::<usize>(), 1, "{line} is cut in Speak");
    }
    assert_eq!(arabic::ArabicFrontEnd(ArabicDialect::Msa).word("سَ\u{FEFB}م").len(), 2);
}

#[test]
fn every_letter_of_the_alphabet_reads_in_every_position() {
    let letters = [
        ('ب', "b"), ('ت', "t"), ('ث', "θ"), ('ج', "dʒ"), ('ح', "ħ"), ('خ', "x"), ('د', "d"), ('ذ', "ð"), ('ر', "ɾ"),
        ('ز', "z"), ('س', "s"), ('ش', "ʃ"), ('ص', "sˤ"), ('ض', "dˤ"), ('ط', "tˤ"), ('ظ', "ðˤ"), ('ع', "ʕ"),
        ('غ', "ɣ"), ('ف', "f"), ('ق', "q"), ('ك', "k"), ('ل', "l"), ('م', "m"), ('ن', "n"), ('ه', "h"), ('و', "w"),
        ('ي', "j"), ('ء', "ʔ"), ('أ', "ʔ"), ('ؤ', "ʔ"), ('ئ', "ʔ"),
    ];
    for (letter, ipa) in letters {
        // first with each short vowel, between vowels, doubled, and last with a sukūn
        for (mark, vowel) in [('\u{064E}', "a"), ('\u{0650}', "i"), ('\u{064F}', "u")] {
            assert_eq!(said(&format!("{letter}{mark}بَ")), format!("{ipa} ˈ{vowel} b a"), "{letter} first");
        }
        assert_eq!(said(&format!("بَ{letter}َبَ")), format!("b ˈa {ipa} a b a"), "{letter} between vowels");
        assert_eq!(said(&format!("بَ{letter}َّبَ")), format!("b ˈa {ipa}ː a b a"), "{letter} doubled");
        assert_eq!(said(&format!("بَبَ{letter}ْ")), format!("b ˈa b a {ipa}"), "{letter} last");
    }
    assert_eq!(said_in("جَثَذَظَقَ", ArabicDialect::Egyptian), "g a s a z ˈa zˤ a ʔ a");
}

#[test]
fn sing_shows_on_each_note_the_letters_sung_on_it() {
    // a long vowel's letter was shown on the next note (كِ · تَ · ابٌ)
    assert_eq!(sung("كِتَابٌ"), "كِ[k|i|] تَا[t|a|] بٌ[b|u|n]");
    assert_eq!(sung("يَقُولُونَ"), "يَ[j|a|] قُو[q|u|] لُو[l|u|] نَ[n|a|]");
    assert_eq!(sung("مُوسِيقَى"), "مُو[m|u|] سِي[s|i|] قَى[q|a|]");
    // a coda written without its sukūn too
    assert_eq!(sung("مَكتَبٌ"), "مَك[m|a|k] تَ[t|a|] بٌ[b|u|n]");
    // the article's letters stay on its note; a sun letter is on both sides of the break
    assert_eq!(sung("الْقَمَرُ"), "الْ[|a|l] قَ[q|a|] مَ[m|a|] رُ[ɾ|u|]");
    assert_eq!(sung("الشَّمْسُ"), "ال[|a|ʃ] شَّمْ[ʃ|a|m] سُ[s|u|]");
    assert_eq!(sung("وَالشَّمْسِ"), "وَال[w|a|ʃ] شَّمْ[ʃ|a|m] سِ[s|i|]");
    assert_eq!(sung("السلام"), "ال[|a|s] س[s|a|] لام[l|a|m]");
    assert_eq!(sung("حياة"), "ح[ħ|a|] ياة[j|a|]");
    // whatever the word, its notes' letters put together are the word
    for word in ["الِاسْتِقْلَالُ", "مُسْتَشْفًى", "أُولَئِكَ", "ذَهَبُوا", "وَبِالشَّمْسِ", "كـــتَـــبَ", "الثلاثاء", "حالياً", "موسيقى"] {
        let chips: String = arabic::ArabicFrontEnd(ArabicDialect::Msa).word(word).iter().map(|s| s.text.as_str()).collect();
        assert_eq!(chips, word);
    }
}

#[test]
fn a_doubled_consonant_closes_one_note_and_opens_the_next() {
    // it was one long onset (mu-ħa-mːa-dun), 240 ms of consonant at the start of a note
    assert_eq!(sung("مُحَمَّدٌ"), "مُ[m|u|] حَ[ħ|a|m] مَّ[m|a|] دٌ[d|u|n]");
    assert_eq!(sung("مَدَّ"), "مَ[m|a|d] دَّ[d|a|]");
    assert_eq!(sung("قُوَّةٌ"), "قُ[q|u|w] وَّ[w|a|] ةٌ[t|u|n]");
    let note = &arabic::ArabicFrontEnd(ArabicDialect::Msa).word("مَدَّ")[1];
    assert_eq!((note.onset[0].dur, note.nucleus.dur), (None, None), "a sung note sets its own lengths");
    // in speech it is one long consonant
    assert_eq!(said("مَدَّ"), "m ˈa dː a");
}

// ------------------------------------------------------------------------------------------
// Found by review of the reader above: each a word it read wrong, most of them right before it.

/// No note without a vowel, none that starts with two consonants.
fn singable(word: &str) {
    let syllables = arabic::ArabicFrontEnd(ArabicDialect::Msa).word(word);
    assert!(!syllables.is_empty(), "{word} has no syllable");
    for s in &syllables {
        assert!(s.onset.len() <= 1, "{word}: a cluster starts {}", s.text);
    }
}

#[test]
fn a_letter_before_madda_keeps_its_vowel() {
    // آ was taken for a vowel's letter, so the letter before it had none: [mʔaː], [ɾʔaːh]
    assert_eq!(said("مآسي"), "m a ʔ ˈaː s iː");
    assert_eq!(said("رآه"), "ɾ a ʔ ˈaː h");
    assert_eq!(said("مكافآت"), "m a k aː f a ʔ ˈaː t");
    assert_eq!(said("منشآت"), "m a n ʃ a ʔ ˈaː t");
    // after a short vowel it closes that syllable
    assert_eq!(said("مرآة"), "m a ɾ ʔ ˈaː");
    assert_eq!(said("ظمآن"), "ðˤ a m ʔ ˈaː n");
    assert_eq!(said("الآن"), "a l ʔ ˈaː n");
    for word in ["مآل", "مآذن", "لآلئ", "سآتي", "كآبة", "رآهُ"] {
        singable(word);
    }
}

#[test]
fn a_ta_marbuta_after_a_long_vowel_closes_the_last_syllable() {
    // the stress fell a syllable early: [ˈħajaː], [muˈbaːɾaː]
    assert_eq!(said("حَيَاة"), "ħ a j ˈaː");
    assert_eq!(said("قَنَاة"), "q a n ˈaː");
    assert_eq!(said("مُبَارَاة"), "m u b aː ɾ ˈaː");
    assert_eq!(said("الْفَتَاة"), "a l f a t ˈaː");
    assert_eq!(said("حَيَاةٌ"), "ħ a j ˈaː t u n");
    assert_eq!(said("مَدْرَسَة"), "m ˈa d ɾ a s a");
}

#[test]
fn tanwin_on_the_alif_after_a_written_fatha_keeps_its_n() {
    // كِتَابَاً was [kitaːba.a]: the /n/ lost and a note with only a vowel added
    for word in ["كِتَابَاً", "كِتَاباً"] {
        assert_eq!(said(word), said("كِتَابًا"), "{word}");
    }
    assert_eq!(said("شُكْرَاً"), "ʃ ˈu k ɾ a n");
    assert_eq!(said("هُدَىً"), "h ˈu d a n");
    assert_eq!(said("مَسَاءً"), "m a s ˈaː ʔ a n");
    // the alif of tanwīn is not a letter of the word: يوماً reads as يوم does
    assert_eq!(said("يوماً"), "j ˈa w m a n");
    assert_eq!(said("ليلاً"), "l ˈa j l a n");
    // with no other mark the word is CVC-Can (شكراً); after a long vowel the letter has a vowel
    assert_eq!(said("شكراً"), "ʃ ˈa k ɾ a n");
    assert_eq!(said("دائماً"), "d ˈaː ʔ a m a n");
}

#[test]
fn a_particle_before_a_listed_word_or_a_hamza_takes_no_stress() {
    // marked, these were stressed on the particle (وَمِنْ [ˈwamin]) and unmarked on the word
    assert_eq!(said("وَمِنْ"), "w a m ˈi n");
    assert_eq!(said("وَلَمْ"), "w a l ˈa m");
    assert_eq!(said("فَقَدْ"), "f a q ˈa d");
    assert_eq!(said("بِمَا"), "b i m ˈaː");
    assert_eq!(said("وَهُوَ"), "w a h ˈu w a");
    assert_eq!(said("وَأَنَا"), "w a ʔ ˈa n aː");
    assert_eq!(said("وأكل"), "w a ʔ ˈa k a l");
    assert_eq!(said("لأن"), "l i ʔ ˈa nː a");
    // a word that begins with the same letter keeps the stress the rule gives
    assert_eq!(said("وَهَمَ"), "w ˈa h a m a");
    assert_eq!(said("فَقَدَ"), "f ˈa q a d a");
    assert_eq!(said("وَلَدٌ"), "w ˈa l a d u n");
    assert_eq!(said("بَلَدٌ"), "b ˈa l a d u n");
}

#[test]
fn an_ending_does_not_change_how_a_short_word_reads() {
    // بيت was [bajt] and بيتي [biːtiː]
    assert_eq!(said("بيتي"), "b ˈa j t iː");
    assert_eq!(said("بيتنا"), "b ˈa j t a n aː");
    assert_eq!(said("عيني"), "ʕ ˈa j n iː");
    assert_eq!(said("ليلة"), "l ˈa j l a");
    assert_eq!(said("عليهم"), "ʕ a l ˈa j h i m");
    // a longer word still has the long vowel
    assert_eq!(said("كبير"), "k a b ˈiː ɾ");
    assert_eq!(said("بعيد"), "b a ʕ ˈiː d");
    // a hamza's own vowel before a wāw, also after the article and a particle (الأولاد was [alʔuːlaːd])
    assert_eq!(said("أولاد"), "ʔ a w l ˈaː d");
    assert_eq!(said("الأولاد"), "a l ʔ a w l ˈaː d");
    assert_eq!(said("وأولاد"), "w a ʔ a w l ˈaː d");
    assert_eq!(said("الأولى"), "a l ʔ ˈuː l aː");
    // a wāw before the last tāʾ marbūṭa starts its syllable (قهوة was [qahawa])
    assert_eq!(said("قهوة"), "q ˈa h w a");
    assert_eq!(said("دعوة"), "d ˈa ʕ w a");
    assert_eq!(said("سنوات"), "s a n a w ˈaː t");
}

#[test]
fn a_lam_that_is_the_words_own_is_kept() {
    // للذي was [liðːiː] and بالذي [biðːiː]: the word's lām taken for the article's
    assert_eq!(said("للذي"), "l i lː ˈa ð iː");
    assert_eq!(said("بالذي"), "b i lː ˈa ð iː");
    assert_eq!(said("كالتي"), "k a lː ˈa t iː");
    assert_eq!(said("للغة"), "l i lː ˈu ɣ a");
    assert_eq!(said("لليل"), "l i lː ˈa j l");
    // after a lām the article's alif is never written: لالالا is not لِ and the article
    assert_eq!(said("لالالا"), "l aː l ˈaː l aː");
    // the article still reads after لِ
    assert_eq!(said("للحب"), "l i l ħ ˈa b");
    assert_eq!(said("للوطن"), "l i l w ˈa tˤ a n");
    // a sukūn mistyped on the article's lām before a doubled sun letter
    assert_eq!(said("الْشَّمْسُ"), "a ʃː ˈa m s u");
}

#[test]
fn hamzat_al_wasl_inside_a_word_is_silent_only_where_one_can_be() {
    // after the article's lām, which has a kasra only before one
    assert_eq!(said("الاسْمُ"), "a l ˈi s m u");
    assert_eq!(said("الاسْتِقْلَالُ"), "a l i s t i q l ˈaː l u");
    assert_eq!(said("وَالِاسْمُ"), "w a l ˈi s m u");
    assert_eq!(said("بِالِاسْمِ"), "b i l ˈi s m i");
    assert_eq!(said("لِلِاسْمِ"), "l i l ˈi s m i");
    assert_eq!(said("وَالِاتِّحَادُ"), "w a l i tː i ħ ˈaː d u");
    // before Form VIII's doubled first letter (وَاتَّخَذَ was [waːtːaxaða])
    assert_eq!(said("وَاتَّخَذَ"), "w a tː ˈa x a ð a");
    assert_eq!(said("وَادَّعَى"), "w ˈa dː a ʕ aː");
    assert_eq!(said("كَافَّة"), "k ˈaː fː a");
    // with the sukūn left off, where the shape is sure
    assert_eq!(said("وَاستَمَعَ"), "w a s t ˈa m a ʕ a");
    assert_eq!(said("بِاسمِهِ"), "b ˈi s m i h i");
    // written with the vowel it has at the start of a sentence
    assert_eq!(said("وَاِسْتَمَعَ"), said("وَاسْتَمَعَ"));
    assert_eq!(said("وَاُكْتُبْ"), "w ˈa k t u b");
    // a long ā in a borrowed word is not one: only بِ and لِ have a kasra, and a word that starts
    // with a waṣl has three letters after it or is اسم، ابن
    assert_eq!(said("بَارْك"), "b ˈaː ɾ k");
    assert_eq!(said("كَارْت"), "k ˈaː ɾ t");
    // a hamza left off its alif keeps its vowel and is said
    assert!(said("فَاِنْسَانٌ").starts_with("f a ʔ i n s"));
    // its vowel: /u/ with the stem's, also in a short verb and with a doubled letter
    assert_eq!(said("ادْعُ"), "ˈu d ʕ u");
    assert_eq!(said("اتُّخِذَ"), "u tː ˈu x i ð a");
    assert_eq!(said("ٱسْمُهُ"), "ˈi s m u h u");
    // with no marks, by the word's shape
    assert_eq!(said("اجتماع"), "i dʒ t a m ˈaː ʕ");
    assert_eq!(said("الاجتماع"), "a l i dʒ t a m ˈaː ʕ");
    assert_eq!(said("انتظر"), "ˈi n t a ðˤ a ɾ");
    assert_eq!(said("باستخدام"), "b i s t a x a d ˈaː m");
    assert_eq!(said("واستمع"), "w ˈa s t a m a ʕ");
    // the nouns that begin with one, whose second letter never has a vowel (اسم was [isam])
    assert_eq!(said("اسم"), "ˈi s m");
    assert_eq!(said("ابني"), "ˈi b n iː");
    assert_eq!(said("اثنان"), "i θ n ˈaː n");
    assert_eq!(said("الاسم"), "a l ˈi s m");
    assert_eq!(said("باسم"), "b ˈi s m");
    assert_eq!(said("وابنه"), "w ˈa b n a h");
    assert_eq!(said("باكستان"), "b aː k a s a t ˈaː n");
    // and a hamza left off where the shape is another's (اسماء was [ismaːʔ], الامر [alimar])
    assert_eq!(said("اسماء"), "ʔ a s m ˈaː ʔ");
    assert_eq!(said("الامر"), "a l ʔ ˈa m a ɾ");
    assert_eq!(said("اصدقاء"), "ʔ a sˤ d a q ˈaː ʔ");
}

#[test]
fn a_letter_left_bare_in_a_marked_word_still_reads() {
    // a wāw or yāʾ that starts the word (يدٌ was [jdun], يكْتُبُ [jktubu])
    assert_eq!(said("يدٌ"), "j ˈa d u n");
    assert_eq!(said("يوْمٌ"), "j ˈa w m u n");
    assert_eq!(said("يكْتُبُ"), "j ˈa k t u b u");
    assert_eq!(said("ولَدٌ"), "w ˈa l a d u n");
    assert_eq!(said("الْولَدُ"), "a l w ˈa l a d u");
    // a shadda typed without its vowel (مُحَمّدٌ was [muħamːdun])
    assert_eq!(said("مُحَمّدٌ"), said("مُحَمَّدٌ"));
    assert_eq!(said("عَلّمَ"), "ʕ ˈa lː a m a");
    assert_eq!(said("الشّمْسُ"), said("الشَّمْسُ"));
    assert_eq!(said("اللّيْلُ"), said("اللَّيْلُ"));
    assert_eq!(said("قُوّةٌ"), said("قُوَّةٌ"));
    // a sun letter after the article
    assert_eq!(said("السلَامُ"), "a sː a l ˈaː m u");
    // the letter whose sukūn is left off before a long vowel's letter (إِسلامٌ was [ʔisalaːmun])
    assert_eq!(said("إِسلامٌ"), "ʔ i s l ˈaː m u n");
    assert_eq!(said("تَعليمٌ"), "t a ʕ l ˈiː m u n");
    assert_eq!(said("مَكتوبٌ"), "m a k t ˈuː b u n");
    assert_eq!(said("مَكتب"), "m ˈa k t a b");
    // a sukūn on the first letter, as dialects are written: the helping vowel
    assert_eq!(said("كْتَاب"), "i k t ˈaː b");
    for word in ["وقْتٌ", "اليوْمَ", "يسْتَطِيعُ", "السّيْفُ", "مَرّةً", "عَامّةً", "إِنّهُ", "كُلّمَا", "حيّ", "لمْ"] {
        singable(word);
    }
}

#[test]
fn the_ways_a_word_is_typed_read_the_same() {
    // a fatḥa or a shadda typed after the alif of لا (سَلاَم was [salam])
    assert_eq!(said("سَلاَم"), said("سَلَام"));
    assert_eq!(said("لاَ"), "l ˈaː");
    assert_eq!(said("إِلاَّ"), "ʔ ˈi lː aː");
    assert_eq!(said("سَ\u{FEFB}\u{064E}م"), said("سَلَام"));
    // a vowel's letter held (يااااا was a note for each alif)
    assert_eq!(said("ياااا"), said("يا"));
    assert_eq!(said("حلوووو"), said("حلو"));
    assert_eq!(arabic::ArabicFrontEnd(ArabicDialect::Msa).word("لاااا").len(), 1);
    // other keyboards' hāʾ and tāʾ marbūṭa, the Maghreb's gāf and qāf
    assert_eq!(said("\u{06BE}ذا"), said("هذا"));
    assert_eq!(said("\u{06C1}ذا"), said("هذا"));
    assert_eq!(said("كتاب\u{06C3}"), said("كتابة"));
    assert_eq!(said("\u{06AD}ول"), said("گول"));
    assert_eq!(said("\u{06A7}لب"), said("قلب"));
    // alif waṣla where an alif is listed
    assert_eq!(said("ٱلَّذِي"), said("الَّذِي"));
    // a dagger alif typed with another vowel is still one vowel (بِٰ was [bi.aː], a note of its own)
    assert_eq!(said("ب\u{0650}\u{0670}"), "b ˈaː");
    // the small wāw of Quranic print is skipped like its other signs
    assert_eq!(said("طَاوُ\u{06E5}سٌ"), said("طَاوُسٌ"));
    assert_eq!(sung_line("طَاوُ\u{06E5}سٌ").iter().filter(|s| s.word_end).count(), 1);
}

#[test]
fn a_listed_spelling_is_not_read_into_another_word() {
    // the silent wāw of عمرو had a vowel said in its place
    assert_eq!(said("عمرو"), "ʕ ˈa m ɾ");
    assert_eq!(said("أولو"), "ʔ ˈu l uː");
    // a word with the same letters and another vowel is not the listed one (لَكُنَّ was [laːkunːa])
    assert_eq!(said("لَكُنَّ"), "l a k ˈu nː a");
    assert_eq!(said("لَكِنَّ"), "l aː k ˈi nː a");
    assert_eq!(said("ثلاثمائة"), "θ a l aː θ ˈu m i ʔ a");
}

#[test]
fn a_wasl_after_a_particle_is_told_from_a_long_a() {
    // the sukūn left off before Form VIII's tāʾ and on Form VII's nūn (وَاجتَمَعَ was [waːdʒatamaʕa])
    assert_eq!(said("وَاجتَمَعَ"), "w a dʒ t ˈa m a ʕ a");
    assert_eq!(said("وَانكَسَرَ"), "w a n k ˈa s a ɾ a");
    assert_eq!(said("بِانتِظَارِ"), "b i n t i ðˤ ˈaː ɾ i");
    assert_eq!(said("لِاجتِمَاعٍ"), "l i dʒ t i m ˈaː ʕ i n");
    // written with the kasra it has at the start of a sentence
    assert_eq!(said("وَاِنْكَسَرَ"), "w a n k ˈa s a ɾ a");
    assert_eq!(said("وَاِجْلِسْ"), "w ˈa dʒ l i s");
    assert_eq!(said("لِاِنْقِطَاعِ"), "l i n q i tˤ ˈaː ʕ i");
    // a long vowel after the second letter is the verb's own at the end of the word, or a long ā
    assert_eq!(said("وَادْعُوا"), "w ˈa d ʕ uː");
    assert_eq!(said("وَاخْتَارَ"), "w a x t ˈaː ɾ a");
    // a borrowed word keeps its long ā: a long ū or ī inside it, or no noun's shape after بِ لِ كَ
    assert_eq!(said("كَارْتُونٌ"), "k aː ɾ t ˈuː n u n");
    assert_eq!(said("كَانْتِينٌ"), "k aː n t ˈiː n u n");
    assert_eq!(said("كَابْتِنٌ"), "k ˈaː b t i n u n");
    assert_eq!(said("فَايْرُوسٌ"), "f aː j ɾ ˈuː s u n");
    // a letter left without its vowel after a long ā is not a sukūn left off
    assert_eq!(said("كَاتبٌ"), "k ˈaː t a b u n");
    assert_eq!(said("وَاحدَةٌ"), "w aː ħ ˈa d a t u n");
    // the article before another waṣl, with the particle or the sukūn left bare
    assert_eq!(said("فالِاسْمُ"), "f a l ˈi s m u");
    assert_eq!(said("بالِاتِّحادِ"), "b i l i tː i ħ ˈaː d i");
    assert_eq!(said("الِاسمُ"), "a l ˈi s m u");
    assert_eq!(said("الِاجتِمَاعُ"), "a l i dʒ t i m ˈaː ʕ u");
    // with no marks, by the word's shape, also after a particle and under an ending
    assert_eq!(said("واجتمع"), "w ˈa dʒ t a m a ʕ");
    assert_eq!(said("وانتظر"), "w ˈa n t a ðˤ a ɾ");
    assert_eq!(said("بانتظار"), "b i n t a ðˤ ˈaː ɾ");
    assert_eq!(said("وانفجار"), "w a n f a dʒ ˈaː ɾ");
    assert_eq!(said("اجتمعوا"), "i dʒ t ˈa m a ʕ uː");
    assert_eq!(said("انتظرت"), "i n t ˈa ðˤ a ɾ a t");
    assert_eq!(said("اشتريت"), "i ʃ t a ɾ ˈiː t");
    assert_eq!(said("اختيار"), "i x t a j ˈaː ɾ");
    assert_eq!(said("انتهاء"), "i n t a h ˈaː ʔ");
    assert_eq!(said("انكسر"), "ˈi n k a s a ɾ");
    // with only the ending marked
    assert_eq!(said("باسمِ"), "b ˈi s m i");
    assert_eq!(said("واسمُهُ"), "w ˈa s m u h u");
    assert_eq!(said("وابنُهُ"), "w ˈa b n u h u");
    assert_eq!(said("اِسم"), "ˈi s m");
    assert_eq!(said("بِاِسم"), "b ˈi s m");
    // a hamza left off, whose shape only looks like one
    assert_eq!(said("اختهم"), "ʔ ˈa x t a h a m");
    assert_eq!(said("انزلت"), "ʔ ˈa n z a l a t");
    assert_eq!(said("انفسهم"), "ʔ a n f ˈa s a h a m");
    assert_eq!(said("اصدقائي"), "ʔ a sˤ d a q ˈaː ʔ iː");
    assert_eq!(said("باكستان"), "b aː k a s a t ˈaː n");
}

#[test]
fn a_listed_word_keeps_its_reading_under_an_ending() {
    // the vowel of the person spoken to (عليكِ was [ʕaliːki])
    assert_eq!(said("عليكِ"), "ʕ a l ˈa j k i");
    assert_eq!(said("إليكِ"), "ʔ i l ˈa j k i");
    assert_eq!(said("والدكِ"), "w aː l ˈi d u k i");
    assert_eq!(said("لَكِنَّكِ"), "l aː k ˈi nː a k i");
    assert_eq!(said("ذَلِكِ"), "ð ˈaː l i k i");
    // a pronoun that is not listed with it (والدنا was [wadːanaː])
    assert_eq!(said("عليكما"), "ʕ a l ˈa j k u m aː");
    assert_eq!(said("لديكم"), "l a d ˈa j k u m");
    assert_eq!(said("والدنا"), "w aː l ˈi d n aː");
    assert_eq!(said("والدهم"), "w aː l ˈi d a h a m");
    assert_eq!(said("والدتنا"), "w aː l i d ˈa t n aː");
    assert_eq!(said("بينهم"), "b ˈa j n a h a m");
    assert_eq!(said("عندي"), "ʕ ˈi n d iː");
    // the accusative (والداً was [wadːan])
    assert_eq!(said("والداً"), "w ˈaː l i d a n");
    assert_eq!(said("محمداً"), "m u ħ ˈa mː a d a n");
    // its shadda typed without the vowel, and the kasra that links a particle to the next word
    assert_eq!(said("ثمّ"), "θ ˈu mː a");
    assert_eq!(said("هنّ"), "h ˈu nː a");
    assert_eq!(said("لأنّ"), "l i ʔ ˈa nː a");
    assert_eq!(said("وَقَدِ"), "w a q ˈa d i");
    // a case vowel inside a hundred
    assert_eq!(said("ثَلَاثَمِائَةٍ"), "θ a l aː θ a m ˈi ʔ a t i n");
    assert_eq!(said("ثَمَانِمِائَة"), "θ a m aː n ˈi m i ʔ a");
    // a hamza typed as a bare alif starts the word, alone or after وَ; elsewhere the alif is a long ā
    assert_eq!(said("وانا"), "w a ʔ ˈa n aː");
    assert_eq!(said("فلان"), "f a l ˈaː n");
    assert_eq!(said("كَانَا"), "k ˈaː n aː");
    assert_eq!(said("بالِه"), "b ˈaː l i h");
    // a particle before a short word with its hamza written
    assert_eq!(said("وَأَبٌ"), "w a ʔ ˈa b u n");
    assert_eq!(said("لِأَخٍ"), "l i ʔ ˈa x i n");
    assert_eq!(said("وَإِذْ"), "w a ʔ ˈi ð");
    // words listed because the rules read them as something else
    assert_eq!(said("عفوا"), "ʕ ˈa f w a n");
    assert_eq!(said("الاف"), "ʔ aː l ˈaː f");
    assert_eq!(said("ولدي"), "w ˈa l a d iː");
    assert_eq!(said("ليسوا"), "l ˈa j s uː");
    assert_eq!(said("بينما"), "b ˈa j n a m aː");
}

#[test]
fn an_ending_keeps_the_diphthong_of_a_three_letter_word() {
    // the alif of the accusative with its tanwīn left off (بيتا was [biːtaː]), a marked pronoun
    assert_eq!(said("بيتا"), "b ˈa j t aː");
    assert_eq!(said("يوما"), "j ˈa w m aː");
    assert_eq!(said("ليلا"), "l ˈa j l aː");
    assert_eq!(said("شيئا"), "ʃ ˈa j ʔ aː");
    assert_eq!(said("بيتُكَ"), "b ˈa j t u k a");
    assert_eq!(said("بيتكِ"), "b ˈa j t a k i");
    assert_eq!(said("يومكَ"), "j ˈa w m a k a");
    assert_eq!(said("يومها"), "j ˈa w m a h aː");
    // not a word whose own letters these are
    assert_eq!(said("عين"), "ʕ ˈa j n");
    assert_eq!(said("سينما"), "s ˈiː n a m aː");
    assert_eq!(said("قيمته"), "q ˈiː m a t a h");
    // the vowel before a doubled yāʾ or wāw that ends the word is its own (عربيّ was [ʕarabajj])
    assert_eq!(said("عربيّ"), "ʕ a ɾ a b ˈi jː");
    assert_eq!(said("عربيّة"), "ʕ a ɾ a b ˈi jː a");
    assert_eq!(said("ذكيّ"), "ð a k ˈi jː");
    assert_eq!(said("عدوّ"), "ʕ a d ˈu wː");
    // not the first letter's, nor inside the word
    assert_eq!(said("حيّ"), "ħ ˈa jː");
    assert_eq!(said("أوّل"), "ʔ ˈa wː a l");
    assert_eq!(said("تطوّر"), "t a tˤ ˈa wː a ɾ");
    // after a long ā a wāw before an alif is a consonant; ية after a particle is an ending
    assert_eq!(said("جاوا"), "dʒ ˈaː w aː");
    assert_eq!(said("بالية"), "b ˈaː l a j a");
    assert_eq!(said("واليد"), "w a l j ˈa d");
}

#[test]
fn a_long_run_of_one_letter_is_read_in_a_blink() {
    // the reader looked along a run of wāw and yāʾ from every letter of it
    let run = "وي".repeat(20_000);
    let started = std::time::Instant::now();
    assert!(!arabic::word_segments(&run, ArabicDialect::Msa).is_empty());
    assert!(started.elapsed().as_secs() < 5);
}
