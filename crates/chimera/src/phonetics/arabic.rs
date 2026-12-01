//! Arabic script → articulatory segments and sung syllables.
//!
//! A word is read once ([`parse`]): its characters are folded to letters carrying their marks
//! ([`glyphs`]), the letters are read into phones that remember the letter they are written with
//! ([`Reader`]), and the phones are split into syllables and stressed. Speak takes the phones
//! ([`word_segments`]) and Sing the syllables ([`ArabicFrontEnd`]), so a chip can't label a note
//! its letters aren't sung on.
//!
//! Tashkīl is authoritative wherever it is written. A letter left unmarked is guessed: a short
//! /a/ where a vowel must be, the long vowel a wāw or yāʾ most often is, and a short table of the
//! commonest function words ([`COMMON`]). The dialect changes only the consonants whose everyday
//! pronunciations differ.

use super::english::{EnglishG2P, Phrase, expand_numbers};
use super::syllables::FrontEnd;
use super::{Intonation, Segment, Syllable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArabicDialect {
    #[default]
    Msa,
    Egyptian,
}

// ---------------------------------------------------------------- letters and marks

const FATHATAN: char = '\u{064B}';
const DAMMATAN: char = '\u{064C}';
const KASRATAN: char = '\u{064D}';
const FATHA: char = '\u{064E}';
const DAMMA: char = '\u{064F}';
const KASRA: char = '\u{0650}';
const SHADDA: char = '\u{0651}';
const SUKUN: char = '\u{0652}';
const MADDA: char = '\u{0653}';
const HAMZA_ABOVE: char = '\u{0654}';
const HAMZA_BELOW: char = '\u{0655}';
const DAGGER_ALIF: char = '\u{0670}';

/// A long vowel lasts this long (s), a short unstressed one this long, and a doubled consonant
/// this long, in speech; a sung note sets its own lengths.
const LONG_VOWEL: f64 = 0.18;
const UNSTRESSED_VOWEL: f64 = 0.085;
const GEMINATE: f64 = 0.24;

/// The letters this front end reads once folded: the Arabic alphabet with its hamza seats, alif
/// waṣla, and the letters Arabic borrows for sounds it has no letter for (پ چ ژ ڤ گ ڨ).
fn is_base_letter(c: char) -> bool {
    matches!(c, '\u{0621}'..='\u{063A}' | '\u{0641}'..='\u{064A}' | '\u{0671}' | 'پ' | 'چ' | 'ژ' | 'ڤ' | 'گ' | 'ڨ')
}

/// A letter that is a vowel's letter or a glide, never a plain consonant.
fn is_weak(c: char) -> bool {
    matches!(c, 'ا' | 'و' | 'ي')
}

/// The marks that say how a letter sounds: tanwīn, the short vowels, shadda, sukūn, a combining
/// madda or hamza (a decomposed آ أ ؤ إ ئ), and the dagger alif.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{0655}' | DAGGER_ALIF)
}

/// What may sit inside a word without changing how it sounds: tatweel, the Quranic annotation
/// signs, and the invisible joiners and direction marks that come with pasted text.
fn is_ignorable(c: char) -> bool {
    matches!(
        c,
        '\u{0640}'
            | '\u{0610}'..='\u{061A}'
            | '\u{0656}'..='\u{065F}'
            | '\u{06D6}'..='\u{06DC}'
            | '\u{06DF}'
            | '\u{06E0}'
            | '\u{06E2}'..='\u{06E8}'
            | '\u{06EA}'..='\u{06ED}'
            | '\u{08CA}'..='\u{08FF}'
            | '\u{061C}'
            | '\u{200C}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'
            | '\u{2066}'..='\u{2069}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{FEFF}'
    )
}

/// Arabic Presentation Forms-B, U+FE80 to U+FEF4: each letter's contextual forms, in order (how
/// many forms each letter has). Text copied out of a PDF or an old page is often in these.
#[rustfmt::skip]
const FORMS_B: &[(char, u32)] = &[
    ('ء', 1), ('آ', 2), ('أ', 2), ('ؤ', 2), ('إ', 2), ('ئ', 4), ('ا', 2), ('ب', 4), ('ة', 2),
    ('ت', 4), ('ث', 4), ('ج', 4), ('ح', 4), ('خ', 4), ('د', 2), ('ذ', 2), ('ر', 2), ('ز', 2),
    ('س', 4), ('ش', 4), ('ص', 4), ('ض', 4), ('ط', 4), ('ظ', 4), ('ع', 4), ('غ', 4), ('ف', 4),
    ('ق', 4), ('ك', 4), ('ل', 4), ('م', 4), ('ن', 4), ('ه', 4), ('و', 2), ('ى', 2), ('ي', 4),
];

/// Fold one typed character to the letters and marks it stands for (Unicode's compatibility
/// mapping, for the characters Arabic text uses), giving each to `put`. False: not Arabic script.
fn fold(c: char, mut put: impl FnMut(char)) -> bool {
    match c {
        _ if is_base_letter(c) || is_mark(c) => put(c),
        // the sukūn of Quranic print
        '\u{06E1}' => put(SUKUN),
        _ if is_ignorable(c) => {}
        // the Persian and Urdu keyboards' kāf, yāʾ and hāʾ
        'ک' | '\u{FB8E}'..='\u{FB91}' => put('ك'),
        'ی' | '\u{FBFC}'..='\u{FBFF}' => put('ي'),
        'ھ' | 'ہ' | '\u{FBA6}'..='\u{FBAD}' => put('ه'),
        'ۃ' => put('ة'),
        // the Maghreb's letters: gāf, vāʾ, and fāʾ and qāf with their dots the other way
        'ڭ' | 'ݣ' | '\u{FBD3}'..='\u{FBD6}' => put('گ'),
        'ڥ' => put('ڤ'),
        'ڢ' => put('ف'),
        'ڧ' => put('ق'),
        '\u{FB50}' | '\u{FB51}' => put('ٱ'),
        '\u{FB56}'..='\u{FB59}' => put('پ'),
        '\u{FB6A}'..='\u{FB6D}' => put('ڤ'),
        '\u{FB7A}'..='\u{FB7D}' => put('چ'),
        '\u{FB8A}' | '\u{FB8B}' => put('ژ'),
        '\u{FB92}'..='\u{FB95}' => put('گ'),
        '\u{FDF2}' => "الله".chars().for_each(put),
        '\u{FE70}' | '\u{FE71}' => put(FATHATAN),
        '\u{FE72}' => put(DAMMATAN),
        '\u{FE74}' => put(KASRATAN),
        '\u{FE76}' | '\u{FE77}' => put(FATHA),
        '\u{FE78}' | '\u{FE79}' => put(DAMMA),
        '\u{FE7A}' | '\u{FE7B}' => put(KASRA),
        '\u{FE7C}' | '\u{FE7D}' => put(SHADDA),
        '\u{FE7E}' | '\u{FE7F}' => put(SUKUN),
        '\u{FE80}'..='\u{FEF4}' => {
            let mut at = 0xFE80;
            for &(letter, forms) in FORMS_B {
                if (c as u32) < at + forms {
                    put(letter);
                    break;
                }
                at += forms;
            }
        }
        // the lām-alif ligatures
        '\u{FEF5}'..='\u{FEFC}' => {
            put('ل');
            put(['آ', 'أ', 'إ', 'ا'][((c as u32 - 0xFEF5) / 2) as usize]);
        }
        _ => return false,
    }
    true
}

/// A letter that can start an Arabic word (as typed: presentation forms and borrowed letters too).
pub fn is_letter(c: char) -> bool {
    let mut first = None;
    fold(c, |x| {
        first.get_or_insert(x);
    }) && first.is_some_and(is_base_letter)
}

fn starts(c: char) -> bool {
    is_letter(c)
}

fn continues(c: char) -> bool {
    fold(c, |_| {})
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum V {
    A,
    I,
    U,
}

impl V {
    fn ipa(self) -> &'static str {
        match self {
            V::A => "a",
            V::I => "i",
            V::U => "u",
        }
    }
}

/// One letter with the marks written on it.
#[derive(Clone, Copy, Debug)]
struct Glyph {
    letter: char,
    /// its short vowel (tanwīn's vowel too)
    vowel: Option<V>,
    tanwin: bool,
    sukun: bool,
    shadda: bool,
    dagger: bool,
    /// the typed character it starts at (a ligature's letters share one)
    at: usize,
}

impl Glyph {
    fn bare(&self) -> bool {
        self.vowel.is_none() && !self.tanwin && !self.sukun && !self.shadda && !self.dagger
    }
    /// a wāw or yāʾ with nothing that makes it a consonant: a long vowel, or a glide
    fn open_glide(&self) -> bool {
        matches!(self.letter, 'و' | 'ي') && self.vowel.is_none() && !self.tanwin && !self.shadda && !self.dagger
    }
    fn mark(&mut self, c: char) {
        match c {
            FATHA | FATHATAN => self.vowel = Some(V::A),
            DAMMA | DAMMATAN => self.vowel = Some(V::U),
            KASRA | KASRATAN => self.vowel = Some(V::I),
            SHADDA => self.shadda = true,
            SUKUN => self.sukun = true,
            DAGGER_ALIF => self.dagger = true,
            MADDA if self.letter == 'ا' => self.letter = 'آ',
            HAMZA_ABOVE => {
                self.letter = match self.letter {
                    'ا' => 'أ',
                    'و' => 'ؤ',
                    'ي' | 'ى' => 'ئ',
                    l => l,
                }
            }
            HAMZA_BELOW if self.letter == 'ا' => self.letter = 'إ',
            _ => {}
        }
        self.tanwin |= matches!(c, FATHATAN | DAMMATAN | KASRATAN);
    }
}

/// A typed word as letters with their marks. A mark before any letter has nothing to sit on.
/// A vowel's letter typed over and over (يااااا، حلوووو) is the one letter, held.
fn glyphs(word: &str) -> Vec<Glyph> {
    let mut out: Vec<Glyph> = Vec::new();
    for (at, c) in word.chars().enumerate() {
        fold(c, |c| {
            if is_mark(c) {
                if let Some(g) = out.last_mut() {
                    g.mark(c);
                }
                return;
            }
            out.push(Glyph { letter: c, vowel: None, tanwin: false, sukun: false, shadda: false, dagger: false, at });
        });
    }
    // three or more of one bare vowel letter are one
    let mut i = 0;
    while i < out.len() {
        let run = out[i..].iter().take_while(|g| g.letter == out[i].letter && g.bare()).count();
        if run >= 3 && is_weak(out[i].letter) {
            out.drain(i + 1..i + run);
        }
        i += 1;
    }
    out
}

fn consonant(c: char, dialect: ArabicDialect) -> &'static str {
    let egyptian = dialect == ArabicDialect::Egyptian;
    match c {
        'ء' | 'أ' | 'إ' | 'ؤ' | 'ئ' | 'آ' => "ʔ",
        'ب' => "b",
        'پ' => "p",
        'ت' => "t",
        'ث' if egyptian => "s",
        'ث' => "θ",
        'ج' if egyptian => "g",
        'ج' => "dʒ",
        'چ' => "tʃ",
        'ح' => "ħ",
        'خ' => "x",
        'د' => "d",
        'ذ' if egyptian => "z",
        'ذ' => "ð",
        'ر' => "ɾ",
        'ز' => "z",
        'ژ' => "ʒ",
        'س' => "s",
        'ش' => "ʃ",
        'ص' => "sˤ",
        'ض' => "dˤ",
        'ط' => "tˤ",
        'ظ' if egyptian => "zˤ",
        'ظ' => "ðˤ",
        'ع' => "ʕ",
        'غ' => "ɣ",
        'ف' => "f",
        'ڤ' => "v",
        'ق' if egyptian => "ʔ",
        'ق' => "q",
        'ك' => "k",
        'گ' | 'ڨ' => "g",
        'ل' => "l",
        'م' => "m",
        'ن' => "n",
        'ه' => "h",
        'و' => "w",
        'ي' => "j",
        // ة ا ى ٱ are read by their own rules
        _ => "",
    }
}

fn is_sun_letter(c: char) -> bool {
    "تثدذرزسشصضطظلن".contains(c)
}

fn is_alif(c: char) -> bool {
    matches!(c, 'ا' | 'ٱ')
}

/// An emphatic consonant: the vowels beside it are said with the tongue root drawn back.
fn is_emphatic(ipa: &str) -> bool {
    matches!(ipa, "sˤ" | "zˤ" | "tˤ" | "dˤ" | "ðˤ" | "ɫ")
}

// ---------------------------------------------------------------- spellings that hide a sound

/// Words spelled by convention, in every text, without a sound they have: a long ā that only the
/// dagger alif (which nobody types) would show, a letter that is silent, or one lām for two.
/// `(letters, the word fully marked, a silent letter's index)`. What is typed on a letter wins; the
/// entry fills the letters left bare, and its dagger alif is always added. One-letter particles may
/// come first (وَهٰذَا، بِذٰلِكَ، كَذٰلِكَ، وَلٰكِنْ، بِالَّذِي). A word typed with another vowel than the
/// entry's is another word (لَكُنَّ is not لٰكِنَّ).
#[rustfmt::skip]
const SPELLINGS: &[(&str, &str, Option<usize>)] = &[
    ("هذا", "هٰذَا", None), ("هذه", "هٰذِهِ", None), ("هذي", "هٰذِي", None), ("هذان", "هٰذَانِ", None),
    ("هذين", "هٰذَيْنِ", None), ("هؤلاء", "هٰؤُلَاءِ", None), ("هكذا", "هٰكَذَا", None),
    ("ذلك", "ذٰلِكَ", None), ("ذلكم", "ذٰلِكُمْ", None), ("ذلكما", "ذٰلِكُمَا", None),
    ("لكن", "لٰكِنْ", None), ("لكنه", "لٰكِنَّهُ", None), ("لكنها", "لٰكِنَّهَا", None), ("لكنهم", "لٰكِنَّهُمْ", None),
    ("لكني", "لٰكِنِّي", None), ("لكنني", "لٰكِنَّنِي", None), ("لكنك", "لٰكِنَّكَ", None), ("لكننا", "لٰكِنَّنَا", None),
    ("لكنكم", "لٰكِنَّكُمْ", None), ("لكنهما", "لٰكِنَّهُمَا", None),
    ("الله", "اللّٰه", None), ("لله", "لِلّٰه", None),
    ("إله", "إِلٰه", None), ("الإله", "الْإِلٰه", None), ("الرحمن", "الرَّحْمٰن", None),
    ("السموات", "السَّمٰوَات", None), ("سموات", "سَمٰوَات", None),
    ("أولئك", "أُولٰئِكَ", Some(1)), ("أولئكم", "أُولٰئِكُمْ", Some(1)), ("أولو", "أُولُو", Some(1)),
    ("مائة", "مِائَة", Some(1)), ("مائتان", "مِائَتَانِ", Some(1)), ("مائتين", "مِائَتَيْنِ", Some(1)),
    ("مائتا", "مِائَتَا", Some(1)), ("مائتي", "مِائَتَيْ", Some(1)),
    ("ثلاثمائة", "ثَلَاثُمِائَة", Some(5)), ("أربعمائة", "أَرْبَعُمِائَة", Some(5)), ("خمسمائة", "خَمْسُمِائَة", Some(4)),
    ("ستمائة", "سِتُّمِائَة", Some(3)), ("سبعمائة", "سَبْعُمِائَة", Some(4)), ("ثمانمائة", "ثَمَانِمِائَة", Some(5)),
    ("تسعمائة", "تِسْعُمِائَة", Some(4)),
    ("عمرو", "عَمْرو", Some(3)),
    // one lām written for the article's and the word's own
    ("الذي", "الَّذِي", None), ("التي", "الَّتِي", None), ("الذين", "الَّذِين", None),
    ("للذي", "لِلَّذِي", None), ("للتي", "لِلَّتِي", None), ("للذين", "لِلَّذِين", None),
];

/// The commonest words of unvowelled text, which the short-/a/ guess gets wrong: read as
/// themselves when typed with no marks, or with marks that are the entry's own (alone, or after
/// وَ or فَ). Nouns have no case
/// vowel; pronouns and particles are in their full form. A word with several readings has its
/// most frequent one (من is "min", not "man"). A hamza typed as a bare alif matches (انا).
#[rustfmt::skip]
const COMMON: &[(&str, &str)] = &[
    ("من", "مِنْ"), ("في", "فِي"), ("على", "عَلَى"), ("إلى", "إِلَى"), ("عن", "عَنْ"), ("مع", "مَعَ"),
    ("هو", "هُوَ"), ("هي", "هِيَ"), ("هم", "هُمْ"), ("هن", "هُنَّ"), ("أنا", "أَنَا"),
    ("أنت", "أَنْتَ"), ("نحن", "نَحْنُ"), ("أنتم", "أَنْتُمْ"), ("أنتما", "أَنْتُمَا"), ("أنتن", "أَنْتُنَّ"),
    ("أن", "أَنْ"), ("إن", "إِنْ"), ("أو", "أَوْ"), ("أم", "أَمْ"), ("ثم", "ثُمَّ"),
    ("بل", "بَلْ"), ("هل", "هَلْ"), ("قد", "قَدْ"), ("لم", "لَمْ"), ("لن", "لَنْ"), ("لو", "لَوْ"), ("كي", "كَيْ"),
    ("لا", "لَا"), ("ما", "مَا"), ("يا", "يَا"), ("كل", "كُلّ"), ("كان", "كَان"), ("ليس", "لَيْس"), ("ليست", "لَيْسَتْ"), ("ليسوا", "لَيْسُوا"), ("ليسا", "لَيْسَا"),
    ("بين", "بَيْن"), ("عند", "عِنْد"), ("بعد", "بَعْد"), ("قبل", "قَبْل"), ("فوق", "فَوْق"), ("تحت", "تَحْت"),
    ("حتى", "حَتَّى"), ("منذ", "مُنْذُ"), ("غير", "غَيْر"), ("مثل", "مِثْل"), ("أي", "أَيّ"),
    ("كيف", "كَيْف"), ("كيفما", "كَيْفَمَا"), ("بينما", "بَيْنَمَا"), ("حيثما", "حَيْثُمَا"), ("أين", "أَيْن"), ("متى", "مَتَى"), ("ماذا", "مَاذَا"), ("لماذا", "لِمَاذَا"),
    ("لأن", "لِأَنَّ"), ("لأنه", "لِأَنَّهُ"), ("لأنها", "لِأَنَّهَا"), ("كأن", "كَأَنَّ"), ("بأن", "بِأَنَّ"),
    ("إذا", "إِذَا"), ("هنا", "هُنَا"), ("هناك", "هُنَاكَ"), ("نعم", "نَعَمْ"), ("الآن", "الْآن"),
    ("يوم", "يَوْم"), ("اليوم", "الْيَوْم"), ("ليلة", "لَيْلَة"), ("الليلة", "اللَّيْلَة"), ("بخير", "بِخَيْر"),
    ("أولى", "أُولَى"), ("الأولى", "الْأُولَى"), ("محمد", "مُحَمَّد"), ("محمدا", "مُحَمَّدًا"), ("آلاف", "آلَاف"), ("عفوا", "عَفْوًا"),
    ("ولدي", "وَلَدِي"),
    // not وَ + the article, nor بِ + the article
    ("والد", "وَالِد"), ("والدا", "وَالِدًا"), ("والدان", "وَالِدَان"), ("والدين", "وَالِدَيْن"), ("والدة", "وَالِدَة"), ("والدي", "وَالِدِي"), ("والدتي", "وَالِدَتِي"), ("والده", "وَالِدُهُ"),
    ("والدها", "وَالِدُهَا"), ("والدك", "وَالِدُكَ"), ("والدته", "وَالِدَتُهُ"), ("والدتها", "وَالِدَتُهَا"), ("والدتك", "وَالِدَتُكَ"),
    ("بالغ", "بَالِغ"), ("بالغة", "بَالِغَة"), ("بالك", "بَالُكَ"), ("باله", "بَالُهُ"), ("بالها", "بَالُهَا"), ("بالنا", "بَالُنَا"),
    // لِ + a word that starts with lām
    ("لليل", "لِلَّيْل"), ("لليلة", "لِلَّيْلَة"), ("للغة", "لِلُّغَة"),
    ("له", "لَهُ"), ("لها", "لَهَا"), ("لي", "لِي"), ("لك", "لَكَ"), ("لنا", "لَنَا"), ("لهم", "لَهُمْ"), ("لكم", "لَكُمْ"),
    ("به", "بِهِ"), ("بها", "بِهَا"), ("فيه", "فِيهِ"), ("فيها", "فِيهَا"), ("منه", "مِنْهُ"), ("منها", "مِنْهَا"),
    ("عليه", "عَلَيْهِ"), ("عليها", "عَلَيْهَا"), ("عليك", "عَلَيْكَ"), ("عليكم", "عَلَيْكُمْ"), ("عليهم", "عَلَيْهِمْ"), ("علينا", "عَلَيْنَا"),
    ("عليكما", "عَلَيْكُمَا"), ("عليهما", "عَلَيْهِمَا"), ("عليهن", "عَلَيْهِنَّ"), ("عليكن", "عَلَيْكُنَّ"),
    ("إليه", "إِلَيْهِ"), ("إليها", "إِلَيْهَا"), ("إليك", "إِلَيْكَ"), ("إليكم", "إِلَيْكُمْ"), ("إليهم", "إِلَيْهِمْ"), ("إلينا", "إِلَيْنَا"),
    ("إليكما", "إِلَيْكُمَا"), ("إليهما", "إِلَيْهِمَا"), ("إليهن", "إِلَيْهِنَّ"), ("إليكن", "إِلَيْكُنَّ"),
    ("لديه", "لَدَيْهِ"), ("لديها", "لَدَيْهَا"), ("لدي", "لَدَيّ"), ("لديك", "لَدَيْكَ"), ("لدينا", "لَدَيْنَا"), ("لديهم", "لَدَيْهِمْ"),
    ("لديكم", "لَدَيْكُمْ"), ("لديكما", "لَدَيْكُمَا"), ("لديهما", "لَدَيْهِمَا"), ("لديهن", "لَدَيْهِنَّ"),
    ("معي", "مَعِي"), ("معه", "مَعَهُ"), ("معها", "مَعَهَا"), ("معك", "مَعَكَ"), ("معنا", "مَعَنَا"), ("معهم", "مَعَهُمْ"), ("معكم", "مَعَكُمْ"),
];

/// The one-letter particles written onto the next word: وَ فَ بِ كَ لِ.
fn is_particle(c: char) -> bool {
    matches!(c, 'و' | 'ف' | 'ب' | 'ك' | 'ل')
}

/// The vowel a particle is said with.
fn particle_vowel(c: char) -> V {
    if matches!(c, 'ب' | 'ل') { V::I } else { V::A }
}

/// Whether the first `p` letters of `gs` can be particles before a word: at most two, وَ or فَ
/// first when there are two (وَبِـ، فَلِـ), none carrying what a particle can't.
fn particles_before(gs: &[Glyph], p: usize) -> bool {
    let plain = |g: &Glyph| is_particle(g.letter) && !g.sukun && !g.shadda && !g.tanwin && !g.dagger;
    match p {
        0 => true,
        1 => plain(&gs[0]),
        2 => plain(&gs[0]) && plain(&gs[1]) && matches!(gs[0].letter, 'و' | 'ف'),
        _ => false,
    }
}

/// The same, where each particle that has a vowel written has its own (بِ، not the بَ of بَارْك).
fn own_particles_before(gs: &[Glyph], p: usize) -> bool {
    particles_before(gs, p) && gs[..p].iter().all(|g| g.vowel.is_none_or(|v| v == particle_vowel(g.letter)))
}

/// Whether the typed letter `g` is the table's letter `c`: itself, an alif typed as alif waṣla
/// or, where `hamzaless`, a hamza typed as a bare alif (انا for أنا).
fn same_letter(g: &Glyph, c: char, hamzaless: bool) -> bool {
    g.letter == c || (hamzaless && g.letter == 'ا' && g.bare() && matches!(c, 'أ' | 'إ' | 'آ')) || (g.letter == 'ٱ' && c == 'ا')
}

/// `hamzaless`: whether a bare alif may stand for a hamza, as the entry's first letter and
/// inside it.
fn same_letters(gs: &[Glyph], letters: &str, hamzaless: (bool, bool)) -> bool {
    gs.len() == letters.chars().count()
        && gs.iter().zip(letters.chars()).enumerate().all(|(k, (g, c))| same_letter(g, c, if k == 0 { hamzaless.0 } else { hamzaless.1 }))
}

/// Whether what is typed on `gs` agrees with a fully marked spelling of the same letters. `all`:
/// every mark must (a word read as a table's word); else only the short vowels (the word spelled
/// by convention, with other marks left to the writer).
///
/// The last letter's vowel is left out: it is the word's case, or the person spoken to (كلِّ،
/// عليكِ، ذٰلِكِ). Where a listed word ends in a sukūn, only the kasra that links it to the next
/// word is (قَدِ; فَقَدَ is another word).
fn agrees(gs: &[Glyph], marked: &[Glyph], all: bool) -> bool {
    let last = gs.len().saturating_sub(1);
    gs.iter().zip(marked).enumerate().all(|(k, (g, m))| {
        if k == last {
            let linking = !m.sukun || g.vowel.is_none() || (g.vowel == Some(V::I) && !g.tanwin);
            return !all || ((!g.shadda || m.shadda) && linking);
        }
        let vowels = g.vowel.is_none() || m.vowel.is_none() || (g.vowel == m.vowel && (!all || !g.tanwin || m.tanwin));
        let rest = (!g.sukun || m.vowel.is_none()) && (!g.shadda || m.shadda) && (g.bare() || !m.sukun || g.sukun);
        vowels && (!all || rest)
    })
}

/// Fill `gs` from a fully marked spelling of the same letters: a bare letter takes the entry's
/// marks (and its hamza, when it was typed as a bare alif), a marked one keeps its own and gains
/// the entry's dagger alif.
fn fill(gs: &mut [Glyph], marked: &[Glyph]) {
    for (g, m) in gs.iter_mut().zip(marked) {
        if g.bare() {
            let letter = if g.letter == 'ا' { m.letter } else { g.letter };
            *g = Glyph { letter, at: g.at, ..*m };
        } else {
            // a shadda typed without its vowel takes the entry's (ثمّ)
            if g.shadda && m.shadda && g.vowel.is_none() && !g.sukun {
                g.vowel = m.vowel;
            }
            g.dagger |= m.dagger;
        }
    }
}

/// The listed word that `gs` is: its letters, its marked spelling and how many of `gs` are its
/// own. A word of three letters or more is also found under a pronoun (والدنا، بينهم، والدتهم).
fn common(gs: &[Glyph], hamzaless: impl Fn(&str) -> (bool, bool)) -> Option<(&'static str, Vec<Glyph>, usize)> {
    if let Some(e) = COMMON.iter().find(|e| same_letters(gs, e.0, hamzaless(e.0))) {
        return Some((e.0, glyphs(e.1), gs.len()));
    }
    const PRONOUNS: [&str; 11] = ["هما", "كما", "هم", "هن", "كم", "كن", "ها", "نا", "ي", "ه", "ك"];
    let typed: String = gs.iter().map(|g| g.letter).collect();
    for pronoun in PRONOUNS {
        let Some(n) = typed.strip_suffix(pronoun).map(|stem| stem.chars().count()).filter(|&n| n >= 3) else { continue };
        for e in COMMON {
            // a tāʾ marbūṭa is written ت before the pronoun
            let found = match e.0.strip_suffix('ة') {
                Some(key) => same_letters(&gs[..n], &format!("{key}ت"), hamzaless(e.0)).then(|| glyphs(&e.1.replacen('ة', "ت", 1))),
                None => same_letters(&gs[..n], e.0, hamzaless(e.0)).then(|| glyphs(e.1)),
            };
            if let Some(marked) = found {
                return Some((e.0, marked, n));
            }
        }
    }
    None
}

/// What the tables know about a word that its letters don't show.
#[derive(Default)]
struct Known {
    /// the particles before a word the tables have, and the لِ of an entry that has it (للذي)
    particles: usize,
    /// a letter that is written and not said
    silent: Option<usize>,
    /// the doubled lām of the name الله, dark unless an /i/ comes before it
    dark_lam: Option<usize>,
}

fn apply_tables(gs: &mut [Glyph]) -> Known {
    let unmarked = gs.iter().all(Glyph::bare);
    for p in 0..=2.min(gs.len()) {
        if !own_particles_before(gs, p) {
            continue;
        }
        // a hamza typed as a bare alif starts the word or follows وَ and فَ (وانا); after another
        // particle a bare alif is a long ā (كانا، باله), and inside an entry it is the hamza only
        // of the whole word (لان) or after the article (والان; not فلان)
        let first = p == 0 || (p == 1 && matches!(gs[0].letter, 'و' | 'ف'));
        let hamzaless = |key: &str| (first, p == 0 || (first && key.starts_with("ال")));
        let spelling = SPELLINGS.iter().find(|e| same_letters(&gs[p..], e.0, hamzaless(e.0))).map(|&(letters, marked, silent)| (letters, glyphs(marked), silent));
        // a spelling with a silent letter has no other reading, whatever its case (ثلاثَمائة)
        if let Some((letters, marked, silent)) = spelling
            && (silent.is_some() || agrees(&gs[p..], &marked, false))
        {
            fill(&mut gs[p..], &marked);
            let after_i = p > 0 && particle_vowel(gs[p - 1].letter) == V::I;
            let dark_lam = (letters == "الله" && !after_i).then_some(p + 2);
            return Known { particles: p + usize::from(letters.starts_with("لل")), silent: silent.map(|k| k + p), dark_lam };
        }
        let Some((letters, marked, own)) = common(&gs[p..], hamzaless) else { continue };
        // any mark typed on the word must be the entry's own (كلّ، ثمَّ), or it is another word (مَن)
        if !agrees(&gs[p..p + own], &marked, true) {
            continue;
        }
        let leaning = first;
        if leaning {
            fill(&mut gs[p..p + own], &marked);
        }
        // after another particle a marked word is read from its own marks; what the table adds
        // is that the letters before it are particles, which take no stress (بِمَا; not وَهَمَ)
        if leaning || !unmarked {
            return Known { particles: p + usize::from(letters.starts_with("لل")), ..Default::default() };
        }
    }
    // a hamza on an alif starts a word: what comes before it are particles (وَأَكَلَ، لِأَنَّ، بأنه)
    for p in 1..=2.min(gs.len()) {
        let hamza = gs.get(p).is_some_and(|g| matches!(g.letter, 'أ' | 'إ') && !g.sukun);
        // a word of two letters only where the hamza's vowel is written (وَأَبٌ; not كأس)
        let long_enough = gs.len() - p >= 3 || (gs.len() - p == 2 && gs[p].vowel.is_some());
        if hamza && own_particles_before(gs, p) && long_enough {
            return Known { particles: p, ..Default::default() };
        }
    }
    Known::default()
}

// ---------------------------------------------------------------- the shape of a word

/// The definite article at the start of a word, found once: its alif (None after لِ, where it
/// isn't written), its lām (None where the stem's own doubled lām stands for both: الَّذِي), and
/// whether a sun letter takes the lām's place.
#[derive(Clone, Copy)]
struct Article {
    alif: Option<usize>,
    lam: Option<usize>,
    sun: bool,
}

/// A word's leading particles, its article and where its stem starts.
#[derive(Clone, Copy, Default)]
struct Shape {
    particles: usize,
    article: Option<Article>,
    stem: usize,
}

fn article_at(gs: &[Glyph], p: usize) -> Option<(Article, usize)> {
    let lam_ok = |g: &Glyph| g.letter == 'ل' && g.vowel.is_none() && !g.shadda && !g.tanwin && !g.dagger;
    // the article's lām and the letter after it: what is marked there settles it (a sukūn on the
    // lām before a moon letter, a shadda on a sun letter); a lām with a sukūn before a sun letter
    // that isn't doubled is the word's own (اِلْتَقَى). With nothing marked, a stem of two letters or more is taken
    // to have the article, since few words begin with a bare alif and lām otherwise.
    let check = |lam: usize| -> Option<bool> {
        let (l, first) = (gs.get(lam).filter(|g| lam_ok(g))?, gs.get(lam + 1)?);
        if is_sun_letter(first.letter) && l.sukun && !first.shadda {
            return None;
        }
        // a shadda on the first letter after a bare lām is the article's lām given way to it,
        // whatever the letter (Cairo's الجَّمَل)
        let sun = is_sun_letter(first.letter) || (first.shadda && !l.sukun);
        let marked = l.sukun || first.shadda;
        // بالية، والية: after a particle, ية alone is an ending, not a word
        let ending = p > 0 && gs.len() - (lam + 1) == 2 && first.letter == 'ي' && gs[lam + 2].letter == 'ة';
        (marked || (gs.len() - (lam + 1) >= 2 && !ending)).then_some(sun)
    };
    // after a lām the article's alif is never written, so an alif there is the word's (لالالا)
    let after_lam = p > 0 && gs[p - 1].letter == 'ل';
    let alif = gs.get(p).filter(|g| is_alif(g.letter) && (g.bare() || (p == 0 && g.vowel == Some(V::A) && !g.tanwin && !g.shadda)));
    if alif.is_some() && !after_lam {
        // one doubled lām for the article's and the stem's own (الَّذِي، الَّتِي)
        if gs.get(p + 1).is_some_and(|g| g.letter == 'ل' && g.shadda) {
            return Some((Article { alif: Some(p), lam: None, sun: false }, p + 1));
        }
        return check(p + 1).map(|sun| (Article { alif: Some(p), lam: Some(p + 1), sun }, p + 2));
    }
    // after لِ the article's alif is not written (لِلْبَيْتِ، لِلشَّمْسِ)
    if after_lam && alif.is_none() {
        return check(p).map(|sun| (Article { alif: None, lam: Some(p), sun }, p + 1));
    }
    None
}

fn shape(gs: &[Glyph]) -> Shape {
    (0..=2.min(gs.len()))
        .filter(|&p| own_particles_before(gs, p))
        .find_map(|p| article_at(gs, p).map(|(a, stem)| Shape { particles: p, article: Some(a), stem }))
        .unwrap_or_default()
}

// ---------------------------------------------------------------- letters to phones

/// One sound of a word and the letter it is written with. `long`: a long vowel, or a doubled
/// consonant.
#[derive(Clone, Copy, Debug)]
struct Phone {
    ipa: &'static str,
    vowel: bool,
    long: bool,
    emphatic: bool,
    glyph: usize,
}

/// What an unmarked wāw or yāʾ is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Glide {
    /// a long vowel: ū, ī
    Long,
    /// the glide that ends a syllable: aw, aj
    Coda,
    /// a consonant before a vowel
    Onset,
}

struct Reader<'a> {
    gs: &'a [Glyph],
    dialect: ArabicDialect,
    shape: Shape,
    known: Known,
    /// every letter that needs a mark has one: nothing is guessed
    strict: bool,
    /// the word ends in a tāʾ marbūṭa after a long vowel (حَيَاة): it closes the last syllable
    closed: bool,
    out: Vec<Phone>,
}

/// What was said just before a consonant: a short vowel, and one that is written (not guessed).
#[derive(Clone, Copy)]
struct Before {
    short: bool,
    written: bool,
}

/// The nouns that begin with hamzat al-waṣl, alone or with a dual ending or a pronoun on them
/// (اسمي، ابنه، امرأة). Words that only begin the same way do not (أسماء، أبناء، أمريكا).
fn wasl_noun(gs: &[Glyph]) -> bool {
    const NOUNS: [&str; 13] = ["اسم", "ابن", "ابنة", "ابنت", "امرأة", "امرأت", "امرؤ", "اثنان", "اثنين", "اثنتان", "اثنتين", "اثنا", "اثني"];
    const ENDINGS: [&str; 14] = ["", "ي", "ه", "ها", "هم", "هما", "هن", "ك", "كم", "كما", "كن", "نا", "ان", "ين"];
    let letters: String = gs.iter().map(|g| if g.letter == 'ٱ' { 'ا' } else { g.letter }).collect();
    NOUNS.iter().any(|noun| letters.strip_prefix(noun).is_some_and(|rest| ENDINGS.contains(&rest)))
}

/// An unmarked word of the form اسْتَفْعَلَ and its nouns (استمع، استخدام), which begin with hamzat
/// al-waṣl; not استاذ, nor a name like كاسترو after its first letter.
fn ista(gs: &[Glyph]) -> bool {
    gs.len() >= 5 && gs[0].letter == 'ا' && gs[1].letter == 'س' && gs[2].letter == 'ت' && !is_weak(gs[3].letter) && gs[gs.len() - 1].letter != 'و'
}

/// An unmarked word whose shape is one that begins with hamzat al-waṣl: a waṣl noun, اسـتـ, the
/// verbal nouns افتعال and انفعال (اجتماع، اختيار، انفجار: a tāʾ third or a nūn second, and an
/// alif fifth; not the plurals أصدقاء، أنبياء) and, where `verbs`, the verbs افتعل and انفعل,
/// alone or with an ending (اجتمع، اجتمعوا، اشتريت، انكسر; not أخت + هم, nor the أفعل of أنزلت).
fn wasl_shape(gs: &[Glyph], verbs: bool) -> bool {
    if wasl_noun(gs) || ista(gs) {
        return true;
    }
    let strong = |g: &Glyph| !is_weak(g.letter) && !matches!(g.letter, 'ة' | 'ء' | 'أ' | 'إ' | 'آ' | 'ؤ' | 'ئ');
    let n = gs.len();
    if n < 5 || gs[0].letter != 'ا' || !strong(&gs[1]) || !strong(&gs[2]) {
        return false;
    }
    let (eighth, seventh) = (gs[2].letter == 'ت', gs[1].letter == 'ن');
    if !eighth && !seventh {
        return false;
    }
    let noun = n >= 6 && gs[4].letter == 'ا' && (strong(&gs[3]) || gs[3].letter == 'ي') && !(gs[n - 1].letter == 'ء' && gs[3].letter == 'ي');
    const ENDINGS: [&str; 12] = ["", "ت", "ن", "ه", "ك", "تم", "نا", "وا", "ني", "ها", "هم", "تا"];
    let (last, ending): (char, String) = (gs[4].letter, gs[5..].iter().map(|g| g.letter).collect());
    let pronoun = n == 5 && matches!((gs[3].letter, last), ('ه' | 'ك', 'م' | 'ن'));
    let fourth = n == 5 && seventh && !eighth && matches!(last, 'ت' | 'ه' | 'ك');
    let verb = verbs && strong(&gs[3]) && (strong(&gs[4]) || last == 'ي') && ENDINGS.contains(&ending.as_str()) && !pronoun && !fourth;
    noun || verb
}

impl Reader<'_> {
    fn consonant(&mut self, ipa: &'static str, long: bool, glyph: usize) {
        self.out.push(Phone { ipa, vowel: false, long, emphatic: false, glyph });
    }

    fn vowel(&mut self, v: V, long: bool, glyph: usize) {
        self.out.push(Phone { ipa: v.ipa(), vowel: true, long, emphatic: false, glyph });
    }

    /// A long vowel's letter: it lengthens the vowel just said when that is its own (a second
    /// such letter adds nothing), and is a long vowel by itself otherwise.
    fn lengthen(&mut self, v: V, glyph: usize) {
        match self.out.last_mut() {
            Some(last) if last.vowel && last.ipa == v.ipa() => last.long = true,
            _ => self.vowel(v, true, glyph),
        }
    }

    fn last_is_vowel(&self) -> bool {
        self.out.last().is_some_and(|p| p.vowel)
    }

    /// The plural wāw before its silent alif (كَتَبُوا، دَعَوْا): only at the end of a word of four
    /// letters or more.
    fn plural_waw(&self, i: usize) -> bool {
        let gs = self.gs;
        // after a long ā the wāw is a consonant (جاوا)
        let after_alif = i >= 1 && gs[i - 1].letter == 'ا' && gs[i - 1].bare();
        i >= 2 && i + 2 == gs.len() && gs[i].letter == 'و' && gs[i].open_glide() && gs[i + 1].letter == 'ا' && gs[i + 1].bare() && !after_alif
    }

    /// Whether the letter after `i` gives it a vowel to stand before: an alif, a tāʾ marbūṭa, or a
    /// wāw or yāʾ that is itself a long vowel.
    fn vowel_letter_follows(&self, i: usize) -> bool {
        self.vowel_letter_within(i, 4)
    }

    /// `depth`: how far along a run of wāw and yāʾ to look, so a long run costs no more.
    fn vowel_letter_within(&self, i: usize, depth: u8) -> bool {
        let Some(next) = self.gs.get(i + 1) else { return false };
        match next.letter {
            'ا' | 'ى' | 'آ' | 'ة' => true,
            'و' | 'ي' if next.open_glide() && !next.sukun => depth > 0 && !self.plural_waw(i + 1) && !self.vowel_letter_within(i + 1, depth - 1),
            _ => false,
        }
    }

    /// Whether the stem is three letters, alone or under an ending that is on the word and not
    /// of it: a pronoun (بيتي، بيتُكَ), the dual and plural's ين, or the alif of tanwīn, typed
    /// with it or not (بيتاً، بيتا).
    fn three_letter_stem(&self) -> bool {
        let gs = &self.gs[self.shape.stem..];
        let n = gs.len();
        let ends = |letters: &str| {
            let k = letters.chars().count();
            n == k + 3 && gs[3..].iter().zip(letters.chars()).all(|(g, c)| g.letter == c)
        };
        n == 3 || ["هما", "كما", "هم", "هن", "كم", "ها", "نا", "ين", "ي", "ه", "ك"].iter().any(|e| ends(e)) || (n == 4 && gs[3].letter == 'ا' && gs[3].bare())
    }

    /// What the wāw or yāʾ at `i`, with no vowel of its own, is.
    fn glide(&self, i: usize) -> Glide {
        let (gs, g) = (self.gs, &self.gs[i]);
        let own = if g.letter == 'و' { V::U } else { V::I };
        let prev = i.checked_sub(1).map(|j| &gs[j]);
        let prev_vowel = prev.filter(|p| !p.tanwin).and_then(|p| p.vowel);
        if g.sukun {
            return if prev_vowel == Some(own) { Glide::Long } else { Glide::Coda };
        }
        let Some(prev) = prev else { return Glide::Onset };
        if i == self.shape.stem || i < self.shape.particles {
            return Glide::Onset;
        }
        if self.plural_waw(i) {
            return if prev_vowel == Some(V::A) { Glide::Coda } else { Glide::Long };
        }
        if self.vowel_letter_follows(i) {
            return Glide::Onset;
        }
        // the vowel written before it decides: its own makes it long, another a diphthong
        if let Some(v) = prev_vowel {
            return if v == own { Glide::Long } else { Glide::Coda };
        }
        if prev.sukun {
            return Glide::Onset;
        }
        // nothing written before it: a guess from here on
        let last = i + 1 == gs.len();
        let first = i - 1 == self.shape.stem;
        match prev.letter {
            // after the short vowel of a hamza or a bare alif that starts the word (أَوْ، أَيْنَ،
            // الأولاد، إِيمَان)
            'إ' if first => return if own == V::I { Glide::Long } else { Glide::Coda },
            'ا' | 'ٱ' | 'أ' if first => return Glide::Coda,
            // after a long ā (شاي، قايل)
            'ا' | 'آ' | 'ى' => return if last { Glide::Coda } else { Glide::Onset },
            _ => {}
        }
        if prev.dagger {
            return if last { Glide::Coda } else { Glide::Onset };
        }
        if last {
            return Glide::Long;
        }
        // between two consonants: the diphthong in a three-letter stem (بيت، يوم، كيف، the
        // commonest pattern of short nouns) whatever ending is on it (بيتي، يوماً), the long vowel
        // in a longer word (جميل، يقول)
        if i == self.shape.stem + 1 && self.three_letter_stem() {
            return Glide::Coda;
        }
        Glide::Long
    }

    /// The vowel guessed after the consonant at `i`, which has none written and no sukūn.
    /// `doubled`: it is a doubled consonant, which can't run into the next one.
    fn guess(&self, i: usize, after: Before, doubled: bool) -> Option<V> {
        let (gs, g) = (self.gs, &self.gs[i]);
        // a particle is never without its vowel
        if i < self.shape.particles {
            return Some(particle_vowel(g.letter));
        }
        // nor before the article's alif where its lām has a kasra (فالِاسْمُ)
        if i < 2 && is_particle(g.letter) && (i + 1..=2).any(|a| self.kasra_article(a)) {
            return Some(particle_vowel(g.letter));
        }
        // the marks decide, but not for a doubled consonant, nor for a wāw or yāʾ that is a
        // consonant here: those are the letters a writer leaves bare
        if self.strict && !doubled && !matches!(g.letter, 'و' | 'ي') {
            return None;
        }
        // the letter after the alif of a waṣl noun never has a vowel (اسم، ابنه، اثنان)
        if i >= 1
            && matches!(gs[i - 1].letter, 'ا' | 'ٱ')
            && (gs[i - 1].bare() || gs[i - 1].vowel == Some(V::I))
            && wasl_noun(&gs[i - 1..])
            && (i - 1 == self.shape.stem || self.inner_wasl(i - 1))
        {
            return None;
        }
        let own = if g.letter == 'إ' { V::I } else { V::A };
        let at = if self.known.silent == Some(i + 1) { i + 2 } else { i + 1 };
        let Some(next) = gs.get(at) else {
            // a lone letter is a particle (و، ب، ل); the last letter of a word has no vowel
            return (gs.len() == 1).then(|| if is_particle(g.letter) { particle_vowel(g.letter) } else { own });
        };
        // a prefix that forms the first syllable with the letter after it: a hamza or an alif
        // (أحمد، إسلام، استمع), the imperfect's ي ت ن (يكتب، تعرف), the m- of places and participles
        // (مكتب، مدرسة، مسلم)
        let prefix = |p: &Glyph| matches!(p.letter, 'ا' | 'ٱ' | 'أ' | 'إ' | 'ي' | 'ت' | 'ن' | 'م') && !p.sukun && !p.shadda && !p.tanwin && !p.dagger;
        let has_vowel = next.vowel.is_some() || next.dagger;
        match next.letter {
            // the letter after supplies the vowel; a tāʾ marbūṭa that is said /t/ has a fatḥa before it
            'ة' if next.vowel.is_some() => Some(V::A),
            // آ is a hamza and its long ā: the letter before it closes the syllable before, where
            // there is one to close (قرآن; not مآل، مكافآت)
            'آ' => (!after.short || doubled).then_some(own),
            'ا' | 'ى' | 'ة' => None,
            'و' | 'ي' if next.open_glide() => match self.glide(at) {
                Glide::Long => None,
                Glide::Coda => Some(own),
                // قهوة، دعوة: the wāw starts the last syllable and this letter closes the first
                Glide::Onset => {
                    let before_wa = next.letter == 'و' && at + 2 == gs.len() && gs[at + 1].letter == 'ة';
                    (!(after.short && before_wa) || doubled).then_some(own)
                }
            },
            // before the doubled yāʾ or wāw that ends a word, its own vowel: the nisba (عربيّ،
            // عربيّة، عدوّ); not the first letter's (حيّ)
            'ي' | 'و' if next.shadda && i > self.shape.stem && {
                let rest: String = gs[at + 1..].iter().map(|g| g.letter).collect();
                ["", "ة", "ا", "ون", "ين", "ات", "ان"].contains(&rest.as_str())
            } =>
            {
                Some(if next.letter == 'ي' { V::I } else { V::U })
            }
            // a consonant before one with no vowel, or before a doubled one, has a vowel
            _ if doubled || next.sukun || next.shadda => Some(own),
            // after a short vowel, a letter before one that has its vowel written is the one whose
            // sukūn was left off (مَدرَسَة، شكراً); so is one before a letter with its long vowel,
            // when the vowel before is written (إِسلام، مَكتوب)
            _ if (after.short && has_vowel) || (after.written && self.vowel_letter_follows(at)) => None,
            _ if has_vowel => Some(own),
            // the second letter of a longer stem closes its first syllable after a prefix
            _ if i == self.shape.stem + 1 && gs.len() - self.shape.stem >= 4 && prefix(&gs[i - 1]) => None,
            _ => Some(own),
        }
    }

    /// The vowel of the bare alif at `i`, which starts the word or follows the article, and
    /// whether it is a hamza left off its alif (said with its glottal stop).
    ///
    /// Where the marks show a hamzat al-waṣl (the word is fully marked, or its next letter has a
    /// sukūn or Form VIII's shadda): /u/ when the verb's stem vowel is /u/ (اُكْتُبْ، اُدْعُ،
    /// اُتُّخِذَ); /a/ for the article's own alif, before a doubled lām (الَّذِي) or a lām that took
    /// a kasra before another waṣl (الِاسْمُ); else /i/ (اِسْتَمَعَ، اِبْن). Otherwise it is most
    /// often a hamza left off, /ʔa/ (انا، احمد), but a waṣl /i/ in the nouns and the verb form
    /// that always have one (اسم، ابن، استمع).
    fn initial_alif(&self, i: usize) -> (V, bool) {
        let gs = &self.gs[i..];
        let noun = wasl_noun(gs);
        let second = gs.get(1);
        let shown = self.strict || second.is_some_and(|g| g.sukun || (g.shadda && matches!(g.letter, 'ت' | 'د' | 'ط')));
        let lam = second.filter(|g| g.letter == 'ل');
        // the article before another waṣl, whatever else is marked (الِاسمُ)
        if lam.is_some_and(|l| l.vowel == Some(V::I) && !l.shadda && gs.get(2).is_some_and(|g| is_alif(g.letter) && g.bare())) {
            return (V::A, false);
        }
        if !shown {
            return if wasl_shape(gs, true) { (V::I, false) } else { (V::A, true) };
        }
        let stem_vowel = second.filter(|g| g.shadda).or(gs.get(2));
        if lam.is_some_and(|l| l.shadda) {
            (V::A, false)
        } else if !noun && stem_vowel.is_some_and(|g| g.vowel == Some(V::U) && !g.tanwin) {
            (V::U, false)
        } else {
            (V::I, false)
        }
    }

    fn first_alif(&mut self, i: usize, long: bool) {
        let (v, hamza) = self.initial_alif(i);
        if hamza {
            self.consonant("ʔ", false, i);
        }
        self.vowel(v, long, i);
    }

    /// Whether the letters after the alif at `i` show it is a hamzat al-waṣl. اسْم and ابْن
    /// apart, such a word has three letters or more after its alif (كَارْت is not one), the first
    /// with a sukūn (اسْتَمَعَ، اكْتُبْ) or Form VIII's shadda (اتَّخَذَ، ادَّعَى، اطَّلَعَ). The sukūn may
    /// be left off before the tāʾ of Forms VIII and X and on the nūn of Form VII (اجتَمَعَ، استَمَعَ،
    /// انكَسَرَ); elsewhere a bare letter after an alif is as likely the one a writer left without
    /// its vowel (كَاتبٌ).
    fn wasl_follows(&self, i: usize) -> bool {
        let gs = self.gs;
        let rest = &gs[i + 1..];
        let Some(next) = rest.first() else { return false };
        if wasl_noun(&gs[i..]) {
            return next.sukun || next.bare();
        }
        if rest.len() < 3 || is_weak(next.letter) {
            return false;
        }
        if next.shadda {
            return matches!(next.letter, 'ت' | 'د' | 'ط');
        }
        let second = &rest[1];
        let tenth = next.letter == 'س' && second.letter == 'ت';
        let vowelled = second.vowel.is_some() && !second.tanwin;
        let left_off = next.bare() && ((tenth && rest.len() >= 4) || (vowelled && (second.letter == 'ت' || (next.letter == 'ن' && rest.len() >= 4))));
        if !next.sukun && !left_off {
            return false;
        }
        // a long ū or ī after the second letter, with more of the word to come, is a borrowed
        // word's (كَارْتُون، كَانْتِين; not وَادْعُوا, nor اسْتِيرَاد)
        let more = rest.get(3).is_some_and(|g| !is_alif(g.letter));
        let borrowed = rest[2].open_glide() && more && matches!((second.vowel, rest[2].letter), (Some(V::U), 'و') | (Some(V::I), 'ي'));
        tenth || !borrowed
    }

    /// Whether the one or two letters before `i` are particles, each with its own vowel written.
    fn after_particles(&self, i: usize) -> bool {
        (1..=2).contains(&i) && own_particles_before(self.gs, i) && self.gs[..i].iter().all(|g| g.vowel.is_some())
    }

    /// Whether the alif at `i` is a hamzat al-waṣl after particles with their vowels written.
    /// بِ، لِ and كَ stand before nouns only, and a noun with a waṣl is اسم، ابن or a verbal noun,
    /// which has an alif further on (بِانْتِظَار; not the borrowed كَابْتِن).
    fn wasl_after_particles(&self, i: usize) -> bool {
        let gs = self.gs;
        if !self.after_particles(i) || !self.wasl_follows(i) {
            return false;
        }
        matches!(gs[i - 1].letter, 'و' | 'ف') || wasl_noun(&gs[i..]) || gs[i + 3..gs.len() - 1].iter().any(|g| g.letter == 'ا' && g.bare())
    }

    /// Whether the alif at `i` is the article's after particles, where its lām has the kasra it
    /// takes before another waṣl (وَالِاسْمُ، بِالِاتِّحَادِ).
    fn kasra_article(&self, i: usize) -> bool {
        let gs = self.gs;
        (1..=2).contains(&i)
            && gs.get(i).is_some_and(|g| g.letter == 'ا' && g.bare())
            && own_particles_before(gs, i)
            && gs.get(i + 1).is_some_and(|l| l.letter == 'ل' && l.vowel == Some(V::I) && !l.shadda && !l.tanwin)
            && gs.get(i + 2).is_some_and(|a| a.letter == 'ا' && a.bare())
    }

    /// Whether the alif at `i`, inside the word, is a hamzat al-waṣl, which is not said there:
    /// after the article's lām, which takes a kasra only before one (الِاسْمُ، لِلِاسْمِ); after
    /// particles, where the letters after it show one (بِاسْمِ، فَاسْتَمَعَ; not the long ā of مَارْس،
    /// يَاسْمِين، بَارْك); and after the particles of a word left unmarked up to there, by its shape
    /// (باستخدام، واجتمع، وابنُهُ).
    fn inner_wasl(&self, i: usize) -> bool {
        let (gs, g) = (self.gs, &self.gs[i]);
        if i == 0 || i + 1 >= gs.len() {
            return false;
        }
        if g.bare() {
            let lam = &gs[i - 1];
            let after_article = i >= 2 && lam.letter == 'ل' && lam.vowel == Some(V::I) && !lam.shadda && !lam.tanwin && matches!(gs[i - 2].letter, 'ا' | 'ٱ' | 'ل');
            let shaped = self.shape.particles > 0 && i == self.shape.stem && gs[i + 1].bare() && wasl_shape(&gs[i..], matches!(gs[i - 1].letter, 'و' | 'ف'));
            return after_article || shaped || self.wasl_after_particles(i);
        }
        // written with the vowel it has at the start of a sentence (وَاِسْتَمَعَ، وَاُكْتُبْ، وَاِنْكَسَرَ).
        // A hamza left off its alif looks the same: إِفْعَال, with its alif fourth (فَاِنْسَان), and
        // the short words (وَاِنْ)
        let own_vowel = matches!(g.vowel, Some(V::I | V::U)) && !g.tanwin && !g.shadda && !g.sukun && !g.dagger;
        let fourth = gs.get(i + 3).is_some_and(|x| x.letter == 'ا' && x.bare()) && gs[i + 2].letter != 'ت';
        own_vowel && !fourth && self.wasl_after_particles(i)
    }

    fn read(&mut self) {
        let gs = self.gs;
        let n = gs.len();
        for (i, g) in gs.iter().enumerate() {
            if self.known.silent == Some(i) {
                continue;
            }
            let article = self.shape.article;
            if let Some(a) = article {
                if a.alif == Some(i) {
                    // "al-" at the start of the word; after a particle the alif is not said
                    if i == 0 {
                        self.vowel(g.vowel.unwrap_or(V::A), false, i);
                    }
                    continue;
                }
                if a.lam == Some(i) {
                    if !a.sun {
                        self.consonant("l", false, i);
                    }
                    continue;
                }
            }
            let prev = i.checked_sub(1).map(|j| &gs[j]);
            match g.letter {
                'ا' | 'ٱ' if i == 0 => {
                    // a hamzat al-waṣl, or a hamza left off its alif
                    match g.vowel {
                        Some(v) => self.vowel(v, n == 1, i),
                        None => self.first_alif(i, n == 1),
                    }
                    continue;
                }
                // the same after the article: in a word with no marks (الاسم، الاول), and where
                // the marks show a waṣl (الاسْمُ)
                'ا' if i == self.shape.stem && article.is_some() && g.bare() && i + 1 < n && (!self.strict || self.wasl_follows(i)) => {
                    self.first_alif(i, false);
                    continue;
                }
                'ٱ' => continue,
                'ا' if self.inner_wasl(i) => continue,
                // the article's alif after particles, where its lām has the kasra it takes
                // before a waṣl (وَالِاسْمُ، بِالِاتِّحَادِ)
                'ا' if self.kasra_article(i) => continue,
                // the alif tanwīn fatḥ is written on (كِتَابًا)
                'ا' | 'ى' if prev.is_some_and(|p| p.tanwin) => continue,
                // the silent alif after the plural wāw
                'ا' if i >= 1 && self.plural_waw(i - 1) => continue,
                'ا' => {
                    match g.vowel {
                        Some(v) => {
                            // a hamza left off its alif inside the word: no vowel runs into another
                            if self.last_is_vowel() {
                                self.consonant("ʔ", false, i);
                            }
                            self.vowel(v, false, i);
                        }
                        None => self.lengthen(V::A, i),
                    }
                    continue;
                }
                // alif maqṣūra: a long ā; a yāʾ written without its dots after a kasra (فِى)
                'ى' => {
                    let v = if prev.is_some_and(|p| p.vowel == Some(V::I)) { V::I } else { V::A };
                    self.lengthen(v, i);
                    continue;
                }
                'آ' => {
                    self.consonant("ʔ", false, i);
                    self.vowel(V::A, true, i);
                    continue;
                }
                'ة' => {
                    // /a/ in pause, /at/ before a case vowel
                    match g.vowel {
                        Some(v) => {
                            self.consonant("t", false, i);
                            self.vowel(v, false, i);
                            if g.tanwin {
                                self.consonant("n", false, i);
                            }
                        }
                        None if !self.last_is_vowel() => self.vowel(V::A, false, i),
                        // after a long ā nothing is added, but the syllable is a closed one
                        None => self.closed = i + 1 == n && self.out.last().is_some_and(|p| p.long),
                    }
                    continue;
                }
                'و' | 'ي' if g.open_glide() => {
                    let own = if g.letter == 'و' { V::U } else { V::I };
                    match self.glide(i) {
                        Glide::Long => {
                            self.lengthen(own, i);
                            continue;
                        }
                        Glide::Coda => {
                            self.consonant(consonant(g.letter, self.dialect), false, i);
                            continue;
                        }
                        Glide::Onset => {}
                    }
                }
                _ => {}
            }
            // a consonant: doubled by a shadda, or as the sun letter that takes the article's lām
            let assimilated = article.is_some_and(|a| a.sun && a.lam.is_some_and(|l| l + 1 == i));
            let doubled = g.shadda || assimilated;
            let ipa = if self.known.dark_lam == Some(i) { "ɫ" } else { consonant(g.letter, self.dialect) };
            let last = self.out.last().copied();
            let short = last.is_some_and(|p| p.vowel && !p.long);
            let after = Before { short, written: short && last.is_some_and(|p| gs[p.glyph].vowel.is_some()) };
            self.consonant(ipa, doubled, i);
            match (g.vowel, g.dagger) {
                // the dagger alif is the vowel, whatever short mark is typed with it
                (_, true) => self.vowel(V::A, true, i),
                (Some(v), false) => self.vowel(v, false, i),
                (None, false) if g.sukun => {}
                (None, false) => {
                    if let Some(v) = self.guess(i, after, doubled) {
                        self.vowel(v, false, i);
                    }
                }
            }
            if g.tanwin {
                self.consonant("n", false, i);
            }
        }
        // No word starts with two consonants, whatever its marks say (a sukūn on the first
        // letter, as dialects are written: كْتَاب): it gets the helping vowel a waṣl would. A word
        // whose marks leave it no vowel at all (جْقْ) is left as written.
        if self.out.len() >= 2 && !self.out[0].vowel && !self.out[1].vowel && self.out.iter().any(|p| p.vowel) {
            let glyph = self.out[0].glyph;
            self.out.insert(0, Phone { ipa: "i", vowel: true, long: false, emphatic: false, glyph });
        }
        // an emphatic colours the vowels beside it
        for i in 0..self.out.len() {
            if !is_emphatic(self.out[i].ipa) {
                continue;
            }
            for j in [i.wrapping_sub(1), i + 1] {
                if let Some(p) = self.out.get_mut(j).filter(|p| p.vowel) {
                    p.emphatic = true;
                }
            }
        }
    }
}

// ---------------------------------------------------------------- syllables and stress

/// A syllable as phone indices. A doubled consonant between two vowels closes one syllable and
/// opens the next, so it is in both.
struct Syl {
    onset: Vec<usize>,
    nucleus: usize,
    coda: Vec<usize>,
}

/// Onsets are one consonant: of the consonants between two vowels the last starts the next
/// syllable (mak-tab, mad-ra-sa), and a doubled one is on both sides (mu-ħam-mad).
fn syllabify(phones: &[Phone]) -> Vec<Syl> {
    let vowels: Vec<usize> = (0..phones.len()).filter(|&i| phones[i].vowel).collect();
    let mut out = Vec::with_capacity(vowels.len());
    let mut start = 0;
    for (k, &v) in vowels.iter().enumerate() {
        let (coda_end, next_start) = match vowels.get(k + 1) {
            None => (phones.len(), phones.len()),
            Some(&nv) if nv == v + 1 => (v + 1, nv),
            Some(&nv) if phones[nv - 1].long => (nv, nv - 1),
            Some(&nv) => (nv - 1, nv - 1),
        };
        out.push(Syl { onset: (start..v).collect(), nucleus: v, coda: (v + 1..coda_end).collect() });
        start = next_start;
    }
    out
}

/// The stressed syllable, by the usual rule for Standard Arabic: a superheavy last syllable
/// (CVVC, CVCC); else a heavy penult (CVV, CVC); else the antepenult. The article and the
/// particles before it are never stressed.
fn stressed(phones: &[Phone], syls: &[Syl], stem: usize, closed: bool) -> Option<usize> {
    let n = syls.len();
    let last = syls.last()?;
    // a doubled consonant that ends the word counts twice
    let final_coda: usize = last.coda.iter().map(|&c| if phones[c].long { 2 } else { 1 }).sum();
    let superheavy = final_coda >= 2 || ((final_coda == 1 || closed) && phones[last.nucleus].long);
    let heavy = |s: &Syl| phones[s.nucleus].long || !s.coda.is_empty();
    let by_rule = if n == 1 || superheavy {
        n - 1
    } else if n == 2 || heavy(&syls[n - 2]) {
        n - 2
    } else {
        n - 3
    };
    // the stem's first syllable is the one with its first vowel, or the particle's when a waṣl
    // left it the stem's first consonant to close on (واستمع is was-ta-maʕ, stressed like istamaʕ)
    let of_stem = |s: &Syl| phones[s.nucleus].glyph >= stem || s.coda.iter().any(|&c| phones[c].glyph >= stem && !phones[c].long);
    let first_of_stem = syls.iter().position(of_stem).unwrap_or(0);
    Some(by_rule.max(first_of_stem))
}

/// A word read: its letters, its sounds, its syllables and the stressed one.
struct Parsed {
    glyphs: Vec<Glyph>,
    phones: Vec<Phone>,
    syllables: Vec<Syl>,
    stressed: Option<usize>,
}

impl Parsed {
    fn segment(&self, i: usize, sung: bool) -> Segment {
        let p = &self.phones[i];
        if !p.vowel {
            // a sung note sets its own lengths
            return Segment { ipa: p.ipa.into(), dur: (p.long && !sung).then_some(GEMINATE), ..Default::default() };
        }
        let stressed = self.stressed.is_some_and(|s| self.syllables[s].nucleus == i);
        let dur = if sung {
            None
        } else if p.long {
            Some(LONG_VOWEL)
        } else if stressed {
            None
        } else {
            Some(UNSTRESSED_VOWEL)
        };
        Segment { ipa: p.ipa.into(), dur, stress: Some(u8::from(stressed)), pharyngealized: p.emphatic.then_some(true), ..Default::default() }
    }
}

fn parse(word: &str, dialect: ArabicDialect) -> Parsed {
    let mut glyphs = glyphs(word);
    for i in 0..glyphs.len() {
        let g = glyphs[i];
        let Some(prev) = i.checked_sub(1).map(|j| glyphs[j]) else { continue };
        let open = !prev.sukun && !prev.tanwin;
        if g.letter == 'ى' && (g.shadda || (g.vowel.is_some() && !g.tanwin)) {
            // a ى with a vowel or a shadda of its own is a yāʾ printed without its dots (هِىَ، عَلِىّ)
            glyphs[i].letter = 'ي';
        } else if matches!(g.letter, 'ا' | 'ى') && g.tanwin && open && prev.vowel.is_none_or(|v| v == V::A) {
            // tanwīn fatḥ typed on its alif (شكراً، كِتَابَاً) is the same word as on the letter
            // before (شكرًا)
            (glyphs[i - 1].vowel, glyphs[i - 1].tanwin) = (Some(V::A), true);
            (glyphs[i].vowel, glyphs[i].tanwin) = (None, false);
        } else if g.letter == 'ا' && !g.tanwin && !g.sukun && (g.vowel == Some(V::A) || (g.vowel.is_none() && g.shadda)) && open && prev.vowel.is_none() && !is_alif(prev.letter) {
            // a fatḥa or a shadda typed after the alif of لا, as older vowelled text has it
            // (سَلاَم، إِلاَّ), belongs to the letter before
            glyphs[i - 1].vowel = g.vowel.or(prev.vowel);
            glyphs[i - 1].shadda |= g.shadda;
            (glyphs[i].vowel, glyphs[i].shadda) = (None, false);
        }
    }
    let known = apply_tables(&mut glyphs);
    let mut shape = shape(&glyphs);
    if shape.article.is_none() {
        // a listed word after its particles (وَهٰذَا، وَمِنْ), and a word with the shape of a waṣl
        // after its own, where nothing is marked that far (باستخدام، واجتمع، وابنُهُ); verbs after
        // وَ and فَ only
        let particles = match known.particles {
            0 => (1..=2.min(glyphs.len().saturating_sub(2)))
                .find(|&p| particles_before(&glyphs, p) && glyphs[..p + 2].iter().all(Glyph::bare) && wasl_shape(&glyphs[p..], matches!(glyphs[p - 1].letter, 'و' | 'ف')))
                .unwrap_or(0),
            p => p,
        };
        shape = Shape { particles, article: None, stem: particles };
    }
    let n = glyphs.len();
    // Marks decide everything when every letter that needs one has one: all but the last letter
    // (a word in pause), the article, and the letters that may be vowels themselves.
    let needs_none = |i: usize, g: &Glyph| {
        i + 1 == n
            || matches!(g.letter, 'ا' | 'ٱ' | 'آ' | 'ى' | 'و' | 'ي' | 'ة')
            || shape.article.is_some_and(|a| a.lam == Some(i))
            || known.silent == Some(i)
    };
    let strict = glyphs.iter().any(|g| g.vowel.is_some()) && glyphs.iter().enumerate().all(|(i, g)| !g.bare() || needs_none(i, g));
    let mut reader = Reader { gs: &glyphs, dialect, shape, known, strict, closed: false, out: Vec::with_capacity(n * 2) };
    reader.read();
    let (phones, closed) = (reader.out, reader.closed);
    let syllables = syllabify(&phones);
    let stressed = stressed(&phones, &syllables, shape.stem, closed);
    Parsed { glyphs, phones, syllables, stressed }
}

/// One Arabic word to IPA segments with stress: what Speak says.
pub fn word_segments(word: &str, dialect: ArabicDialect) -> Vec<Segment> {
    let p = parse(word, dialect);
    (0..p.phones.len()).map(|i| p.segment(i, false)).collect()
}

/// One word's sung syllables, each labelled with the letters sung on it.
fn sung_syllables(word: &str, dialect: ArabicDialect) -> Vec<Syllable> {
    let p = parse(word, dialect);
    let typed: Vec<char> = word.chars().collect();
    // a syllable's letters start at the letter of its first sound; letters that aren't said (the
    // article's lām before a sun letter, a silent alif) stay with the syllable before
    let mut cuts: Vec<usize> = Vec::with_capacity(p.syllables.len() + 1);
    for (k, s) in p.syllables.iter().enumerate() {
        let first = s.onset.first().copied().unwrap_or(s.nucleus);
        let at = if k == 0 { 0 } else { p.glyphs[p.phones[first].glyph].at };
        cuts.push(at.max(cuts.last().copied().unwrap_or(0)));
    }
    cuts.push(typed.len());
    p.syllables
        .iter()
        .enumerate()
        .map(|(k, s)| {
            // two syllables inside one typed character (a ligature) both show it
            let end = cuts[k + 1].max((cuts[k] + 1).min(typed.len()));
            Syllable {
                text: typed[cuts[k]..end].iter().collect(),
                onset: s.onset.iter().map(|&i| p.segment(i, true)).collect(),
                nucleus: p.segment(s.nucleus, true),
                coda: s.coda.iter().map(|&i| p.segment(i, true)).collect(),
                ..Default::default()
            }
        })
        .collect()
}

pub struct ArabicFrontEnd(pub ArabicDialect);

impl FrontEnd for ArabicFrontEnd {
    fn starts(&self, c: char) -> bool {
        starts(c)
    }

    fn continues(&self, c: char) -> bool {
        continues(c)
    }

    fn word(&self, word: &str) -> Vec<Syllable> {
        sung_syllables(word, self.0)
    }
}

fn is_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ',' | ';' | ':' | '!' | '?' | '،' | '؛' | '؟'
    )
}

fn normalize_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from_u32(c as u32 - 0x0660 + u32::from(b'0')).unwrap(),
            '\u{06F0}'..='\u{06F9}' => char::from_u32(c as u32 - 0x06F0 + u32::from(b'0')).unwrap(),
            _ => c,
        })
        .collect()
}

/// Mixed-script text-to-speech. Arabic tokens are always sent through the Arabic articulatory
/// front end; Latin tokens keep the existing English G2P and allophone pass.
pub fn text_to_phrases(text: &str, g2p: &EnglishG2P, dialect: ArabicDialect) -> Vec<Phrase> {
    let mut phrases = Vec::new();
    let mut segments = Vec::new();
    let mut words = Vec::new();
    let mut latin = String::new();
    let normalized = expand_numbers(&text.replace('’', "'"));
    let normalized = normalize_digits(&normalized);
    let normalized = expand_numbers(&normalized);
    let mut chars = normalized.chars().peekable();
    let mut delimiter = String::new();

    let flush = |segments: &mut Vec<Segment>,
                 words: &mut Vec<String>,
                 delimiter: &str,
                 phrases: &mut Vec<Phrase>| {
        if segments.is_empty() {
            return;
        }
        let question = delimiter.contains('?') || delimiter.contains('؟');
        let pause = if delimiter.contains('.') || delimiter.contains('!') || question {
            0.35
        } else if !delimiter.is_empty() {
            0.18
        } else {
            0.3
        };
        phrases.push(Phrase {
            segments: core::mem::take(segments),
            intonation: if question {
                Intonation::Question
            } else {
                Intonation::Statement
            },
            pause,
            words: core::mem::take(words),
        });
    };

    let flush_latin = |latin: &mut String, segments: &mut Vec<Segment>, words: &mut Vec<String>| {
        if latin.trim().is_empty() {
            latin.clear();
            return;
        }
        for phrase in g2p.to_phrases(latin) {
            segments.extend(phrase.segments);
            words.extend(phrase.words);
        }
        latin.clear();
    };

    while let Some(c) = chars.next() {
        if is_punct(c) {
            flush_latin(&mut latin, &mut segments, &mut words);
            delimiter.push(c);
            while chars.peek().is_some_and(|n| is_punct(*n)) {
                delimiter.push(chars.next().unwrap());
            }
            flush(&mut segments, &mut words, &delimiter, &mut phrases);
            delimiter.clear();
            continue;
        }
        if starts(c) {
            flush_latin(&mut latin, &mut segments, &mut words);
            let mut word = String::from(c);
            while chars.peek().is_some_and(|n| continues(*n)) {
                word.push(chars.next().unwrap());
            }
            let mut ws = word_segments(&word, dialect);
            if let Some(last) = ws.last_mut() {
                last.word_end = Some(true);
                segments.append(&mut ws);
                words.push(word);
            }
            continue;
        }
        latin.push(c);
    }
    flush_latin(&mut latin, &mut segments, &mut words);
    flush(&mut segments, &mut words, "", &mut phrases);
    phrases
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An entry of a word table is its key with marks added: a letter changed in one of them
    /// would silently stop the entry from matching, or read a different word.
    #[test]
    fn every_table_entry_spells_its_own_key() {
        let entries = SPELLINGS.iter().map(|&(key, marked, _)| (key, marked)).chain(COMMON.iter().copied());
        for (key, marked) in entries {
            let letters: String = glyphs(marked).iter().map(|g| g.letter).collect();
            assert_eq!(letters, key, "{marked}");
            assert!(glyphs(key).iter().all(Glyph::bare), "{key} has marks in its key");
        }
        for &(key, _, silent) in SPELLINGS {
            assert!(silent.is_none_or(|i| i < key.chars().count()), "{key}");
        }
    }
}
