# Arabic

Sing reads Arabic script wherever it appears in the lyrics; Speak reads it once you choose
**AR**, next to "Text is IPA". The menu beside AR picks the pronunciation: Standard Arabic, or
Egyptian for the five consonants Cairo says differently (ث s, ج g, ذ z, ظ zˤ, ق ʔ).

`crates/chimera/src/phonetics/arabic.rs` reads the spelling by rule. A word is read once, into
sounds that remember the letter they are written with; Speak takes the sounds and Sing the
syllables, so the two never disagree and each note shows the letters sung on it.

## Writing it

- **Write the vowel marks (tashkīl) where you can.** Whatever is marked is read as marked:
  fatḥa, kasra, ḍamma, sukūn, shadda, the three tanwīn, the dagger alif, madda. A fully marked
  line is read exactly; a line with no marks is guessed (below), and the guess is often wrong
  about the short vowels. A mark on the letters that matter is enough to fix a word: `كُتُب`.
- The sukūn can be left off after a short vowel, as much vowelled text leaves it: an unmarked
  letter between marked ones has no vowel (`مَكتَبٌ` is mak-ta-bun). So can the fatḥa under a
  shadda (`مُحَمّد`). After a long vowel write the sukūn (`مَارْس`), and write the vowel of a
  letter that has one: with only its ending marked, `قلمٌ` reads qalmun.
- Type it on any keyboard. The Persian and Urdu keyboards' ک ی ھ ہ ۃ, Egypt's dotless final ى
  (after a kasra), the borrowed letters پ چ ژ ڤ گ ڨ ڭ, text pasted from a PDF (presentation
  forms of single letters, the lām-alif ligatures, ﷲ), decomposed marks, tatweel and invisible
  direction marks are all read as the letters they stand for. A vowel's letter held for effect (`ياااا`) is read
  once: hold a note with `-` instead.
- A hamza typed as a bare alif (`انا`, `الى`, `احمد`) is still said in a word with no marks. In
  a word you mark, type the hamza (`أَحْمَد`): a bare first alif there is hamzat al-waṣl.
- In Sing, Arabic is sung whichever language is chosen; the pronunciation menu shows with AR.
- In Sing a vowel is a note. A doubled consonant closes one note and opens the next
  (مُحَمَّدٌ is mu-ham-ma-dun); `-` alone holds the previous vowel onto the next note.
- Every word is read as if it stood alone, in its full form: the case endings you write are
  sung, and nothing is dropped between words.

## What it does

| | |
|---|---|
| The article | `ال` is /al/ before a moon letter and doubles a sun letter instead (الْقَمَر [alqamar], الشَّمْس [aʃːams]). Its alif is said only at the start of the word: after و ف ب ك ل the particle's vowel runs into the lām (وَالْقَمَرِ [walqamari], لِلشَّمْسِ [liʃːamsi]). A word that only looks like it keeps its sounds (وَالِد، بَالِغ، الْتَقَى) |
| Hamzat al-waṣl | a bare alif that starts a marked word is a short vowel with no glottal stop: /i/, or /u/ when the verb's stem vowel is /u/ (اسْتَمَعَ [istamaʕa], اكْتُبْ [uktub]). After a particle or the article it is silent (بِاسْمِ [bismi], وَاسْتَمَعَ [wastamaʕa], الِاسْمُ [alismu]). A long ā before a sukūn in a borrowed word is told from it where it can be: by a long ū or ī further on, and after بِ لِ كَ, which stand before nouns only, by the lack of a verbal noun's alif (بَارْك [baːrk], كَارْتُون [kaːrtuːn], كَابْتِن [kaːbtin]) |
| Hamza | [ʔ] on every seat (ء أ إ ؤ ئ); آ is [ʔaː], and the letter before it keeps its vowel (مَآل [maʔaːl]) |
| Long vowels | alif, wāw after ḍamma, yāʾ after kasra, alif maqṣūra, the dagger alif. A wāw or yāʾ after fatḥa closes the syllable (يَوْم [jawm], بَيْت [bajt]); one with its own vowel or before a vowel's letter is a consonant |
| Unwritten long ā | read in the words that are spelled without it: هذا هذه ذلك لكن هؤلاء أولئك الله إله الرحمن السموات |
| Silent letters | the alif after the plural wāw (ذَهَبُوا), the alif that carries tanwīn (كِتَابًا), the wāw of أولئك and عمرو, the alif of مائة |
| Tāʾ marbūṭa | /a/ at the end of the word; /at/ before a case vowel or tanwīn (مَدْرَسَة [madrasa], مَدْرَسَةٌ [madrasatun]). After a long ā it is silent and the syllable takes the stress (حَيَاة [ħaˈjaː]) |
| Tanwīn | the vowel and /n/, wherever the mark is typed (on the letter or on its alif) |
| Shadda | in speech one long consonant; in song it closes one note and opens the next |
| Emphatics | ص ض ط ظ are pharyngealized and colour the vowels beside them; the lām of الله is dark unless /i/ comes before it |
| Stress | a last syllable that is superheavy (a long vowel and a consonant, or two consonants); else a heavy penult; else the antepenult. The article takes none, nor does a particle before it, before a listed word or before a hamza (وَمِنْ [waˈmin], وَأَنَا [waˈʔanaː]) |

## Text with no marks

Arabic is usually written without its short vowels, and no rule can put them back: `كتب` is
kataba, kutiba, kutub or kattaba. What an unmarked letter gets, in order:

1. **The commonest words are read as themselves**: about a hundred function words and
   pronouns (من في على إلى هو هي أنا أنت كل ثم يوم الذي التي …), alone, after و and ف, or
   under a pronoun (والدنا، بينهم). Marks that agree with that reading keep it (`كلّ` is still
   kull) and the last letter's vowel is yours (`عليكِ`); any other mark means you are spelling
   the word yourself, and the table steps aside (`مَن`).
2. **The article and the one-letter particles** are recognised without marks (القمر [alqamar],
   والقمر [walqamar], بالقلم [bilqalam], للناس [linːaːs]).
3. **A wāw or yāʾ between consonants** is the long vowel in a word of four letters or more
   (جميل [dʒamiːl], يقول [jaquːl]) and the diphthong in a three-letter one (ليل [lajl], نوم
   [nawm]), also under a pronoun or the alif of the accusative (بيتي، يوما). That is wrong for
   نور and فيل, which need a mark (`نُور`).
4. **A first alif is a hamza left off**, [ʔa] (احمد [ʔaħmad]), unless the word's shape is one
   that begins with hamzat al-waṣl: اسم and ابن, استفعل, افتعل, انفعل and their nouns (استمع
   [istamaʕ], اجتماع [idʒtamaːʕ], انتظر [intaðˤar], انكسر [inkasar]), alone, with an ending or
   after a particle (واجتمعوا، بانتظار).
5. **A prefix closes the first syllable** of a longer word: مدرسة [madrasa], يكتب [jaktab].
6. **Every other consonant takes a short /a/** where Arabic needs a vowel, so no word is ever
   dropped or left without one: كتب [katab], قلب [qalab].

The result is singable and keeps the consonants and long vowels right; the short vowels are a
placeholder. Mark the words that matter.

## Not yet

- **Words don't run together.** In connected speech the article's alif is dropped after another
  word (فِي الْبَيْتِ is [fil.baj.ti], three syllables); here each word keeps its own, which adds
  a syllable.
- No pausal reading: a case ending you write is sung, at the end of a line too.
- Numbers are read out in English in Speak, and skipped in Sing.
- A one-letter particle is recognised only before the article, a listed word, a hamza or a waṣl
  word; before anything else it reads as the word's first letter (واحمد is [waːħamad]; type
  `وأحمد`).
- A hyphen typed inside a word ends the word instead of splitting it.
- Timing in Speak is fixed lengths, not the duration rules: a long vowel is 180 ms and an
  unstressed short one 85 ms, but a stressed short vowel still takes the rules' length, and at
  the end of a phrase can come out longer than a long vowel.
- A doubled ر is a held tap, not a trill; ط and ق are released like ت and ك.
- Egyptian is the five consonants only: no Egyptian vowels, stress or words (final ى is read as
  Standard Arabic reads it).
- No recitation reading: the annotation marks of Quranic print are skipped, so a pasted word
  stays whole, but they change nothing.
- A ligature that is sung on two notes (ﷲ, ﻻ in the middle of a word) is shown whole on both.
  The two-letter ligatures some PDFs use (ﰲ ﲆ, U+FC00–FD3D) are not expanded: their letters
  are lost.
- The Persian keyboard's final ی is read as yāʾ, never as alif maqṣūra.
- A word that its sukūns leave with no vowel (`قْم`) isn't sung.
- A waṣl verb after a particle with its sukūn left off is read only where a ت or ن shows its
  form (وَاجتَمَعَ، وَانكَسَرَ); write the sukūn otherwise (`وَاجْلِسْ`).

## Tests

`crates/chimera/tests/arabic.rs`: one test per rule above with the exact sounds, each bug that
was fixed kept as a case, every letter of the alphabet at the start, middle and end of a word,
and the notes' letters of a word checked to add up to the word.
