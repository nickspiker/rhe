# Rhe

<p align="center">
  <img src="https://raw.githubusercontent.com/nickspiker/rhe/main/logo.png" width="300" alt="Rhe">
</p>

From Greek *rheo* (ῥέω) — to flow.

A phonetic chord engine. You type sounds, not letters. No finger
movement, no spelling, no memorization of key positions. Just hold
the chord that makes the sound and let go.

## The idea

English has 39 sounds. This keyboard uses 9 keys to represent all of
them. Right hand handles consonants (5 bits), left hand handles
vowels (4 bits). You press the sound you want, release, and the
engine converts your phoneme sequence into the correct English word —
spelling, silent letters, and all.

Forget how to spell "subtle"? Doesn't matter. Chord S-AH-T-AH-L and
the engine figures out the rest.

## Layout

```
Left hand (vowels)             Right hand (consonants + mod)
pinky  ring  middle  index     index  middle  ring  pinky  [thumb]

         [word]
         left ⌘
```

- **Left hand**: 4 fingers = 15 vowel chords
- **Right hand**: 4 fingers + thumb (spacebar) = 24 consonant chords
- **Word key** (left ⌘ on macOS, left Alt on Linux, left Win on Windows): held during phoneme input, release commits the word

The thumb (spacebar) is the 5th bit for the right hand. Same finger
position, add thumb = a second consonant: T/N, S/V, D/NG, R/G, etc.
The pairs are placed by frequency, not by voicing (see Consonants).

## Modes

### Phoneme mode (word key held)

Hold the word key. Chord each sound in sequence. Release word key to
commit.

```
"cat" = [word + K] → [word + AE] → [word + T] → [release word]
```

The engine looks up the phoneme sequence in a 135,000-word
pronunciation dictionary and emits the correctly spelled word.

The word is typed into the focused application as you go (live
preview): after each phoneme the engine works out what the buffer
spells so far (the dictionary word if the sequence is one, otherwise
the per-phoneme spelling, or IPA in IPA mode) and emits only the
changed tail. `K` shows "k", `K AE` shows "ka", `K AE T` snaps to
"cat". Releasing the word key adds the trailing space. Undoing a
phoneme shrinks or re-spells the word the same way.

### Roll mode (word key not held)

Common words get shortcut "rolls" — press keys across both hands,
release everything. One gesture = one word. No word key needed.

496 words have rolls assigned, ranked by `frequency × phonemes_saved`.
Right-hand-only slots (31) go to 2+ phoneme words. Two-hand slots
(465) go to 3+ phoneme words. Effort ordering measured on real hands.

Rolls can be typed on 6-key-rollover keyboards by rolling hands
sequentially: left hand down → right hand down → left up → right up.
Keys never all hit zero until the roll is complete.

### Number mode (mid-word mod-tap)

Press mod alone (right thumb) while the word key is held with no other finger pressed. Engine enters number mode. Each single-finger chord then emits a digit:

```
  position:  0    1    2    3    4         5         6    7    8    9
  key:     R-Pky R-Rg R-Md R-Ix R-Idx-In  L-Idx-In L-Ix L-Md L-Rg L-Pky
  digit:    0    1    2    3    4         5         6    7    8    9
```

Hold mod + finger to get the operator on that position instead: `- / * + ) ( = % ^ ,`. Multi-finger no-mod chords emit lowercase Greek consonants matching their symbol-mode placement (same chord shape per letter across both modes — muscle memory transfers); multi-finger left-hand chords emit brackets and math operators (`[ ] { } < > √ ∞ ∂ ∫`).

The all-4-home-row chord on each hand also emits digit 4 (right) and 5 (left) — so layouts that drop the inner-index keys (e.g. the bare-bones "rheboard") still have a complete number layout. Software keyboards keep both paths.

Word release exits number mode with a trailing space. Six L-hand chords transform the just-emitted integer into spelled forms (`cardinal / ordinal / multiplier / group / fraction / prefix`).

### Symbol mode (entered via `+word +mod -word +chord`)

For Greek letters, currency, units, and ASCII punctuation that's awkward to type while rhe is engaged. Entry gesture:

```
+word +mod          (word + thumb held, in either order)
-word               (release word; thumb still held)
+chord              (press a chord finger; SymbolMode fires)
release everything  (chord fires, symbol emits, mode reverts)
```

One symbol per gesture — the chord that triggers entry also fires the symbol. Re-enter for each subsequent glyph.

Right-hand chords emit Greek lowercase consonants, ranked by frequency from an arXiv math/physics corpus:

```
Fingers     Glyph    Fingers          Glyph
─────────────────────────────────────────────
I           λ        I+P              τ
R           β        I+R              δ
P           μ        R+P              η
M           ρ        M+R+P            ψ
all4        π        M+P              κ
M+R         σ        I+R+P            φ
I+M         ω        I+M+P            ζ
```

Left-hand chords carry units, currency, ASCII randos, and Greek vowels — by general-text frequency:

```
Fingers     Glyph    Fingers          Glyph
─────────────────────────────────────────────
I           °        I+P              ~
R           £        I+R              €
P           @        R+P              ;
M           α        M+R+P            ε
all4        #        M+P              υ
M+R         $        I+R+P            |
I+M         ο        I+M+P            `
I+M+R       ι
```

Curated in [`src/layout/en/symbols.rs`](src/layout/en/symbols.rs); the `chord_to_glyph` / `glyph_to_chord` pair share the same array, indexed by effort rank (`crate::layout::effort::RANKING`).

### Suffixes (left hand only, no word key)

15 suffix rolls, ordered by measured finger speed:

```
Index           -s          Ring            -ed
Pinky           -ing        Middle          -ly
All four        -'s         Middle+Ring     -er
Index+Middle    -tion       I+M+R           -al
Index+Pinky     -ment       Index+Ring      -ness
Ring+Pinky      -able       M+R+P           -ive
Middle+Pinky    -ful        I+R+P           -ous
I+M+P           -ity
```

Type "look" (roll) then index alone = "looks". The suffix
backspaces the trailing space, appends itself, adds a new space.
Inflected forms ("looking", "wanted", "tries") are excluded from
rolls — use base word + suffix instead.

### Ordered briefs (homophone splits)

English is riddled with homophones — `to/too/two`, `no/know`,
`here/hear`, `right/write`, `for/four/fore`, `there/their`,
`read/red`, `by/buy/bye`, and so on. They share phoneme sequences,
so the phoneme path can only ever reach one of them (the most
frequent). Unordered briefs would give each word its own chord,
burning slots and obscuring the fact that they *are* the same
sound.

Ordered briefs put every member of a homophone set on the **same**
chord, distinguished by which key the user presses first.

**Finger difficulty for leading a chord** (easiest → hardest):

```
thumb < pinky < index < middle < ring
```

Thumb is the easiest lead because it's strong and independent.
Pinky has its own tendon and drops first cleanly. Ring is
tendon-coupled to middle and the hardest finger to move alone.

**Assignment rule**: easiest-available lead gets the most common
word, hardest-available gets the rare variant. For 3-way sets the
middle-difficulty finger gets the middle-frequency word.

Examples:

```
to / too / two       R-idx + R-mid + thumb
                       thumb-first  → "to"     (most common, easiest lead)
                       index-first  → "too"
                       middle-first → "two"    (rarest, hardest lead)

in / inn             R-mid + thumb
                       thumb-first  → "in"
                       middle-first → "inn"    (middle = hardest here)

there / their        R-mid + R-ring + thumb
                       thumb-first  → "there"
                       ring-first   → "their"  (ring = hardest)

for / four / fore    all four right-hand fingers
                       pinky-first  → "for"
                       middle-first → "four"
                       ring-first   → "fore"

no / know            L-mid + R-mid (symmetric split — hand-dominance rule)
                       right-lead   → "no"     (right hand = more common)
                       left-lead    → "know"
```

The symmetric same-finger-per-hand splits (no/know, here/hear,
right/write) use right-lead = more common instead of the difficulty
ranking, because both fingers in a symmetric pair are the same and
thus equally hard.

Curated in [`src/layout/en/ordered_briefs.rs`](src/layout/en/ordered_briefs.rs).
Each entry claims its chord slot — unordered briefs can't assign
to a claimed slot, so there's always one canonical word mapping
per chord. Every `gen_briefs` run also emits
[`data/homophones.txt`](data/homophones.txt) listing every CMU
collision set among the candidate pool, so new pairs are easy to
spot and add.

Tutor display: when the target is an ordered brief, the cell for
the first-down key renders at full brightness and the rest of the
target keys dim to the dot colour. The brighter cell is the
"press this one first" hint, no extra steps needed.

### Homophone toggle

A word typed by phonemes comes out as the most frequent spelling of
its sound. When that sound has more than one spelling in the
dictionary, the next chord can change it: with the word key up, press
right middle + ring + pinky + thumb (no left-hand key) and release.
The word just typed is replaced by the next spelling, in descending
frequency order, wrapping back to the first (after `to`: its other
spellings in turn, then `to` again). Any other chord drops the toggle.
Not available in IPA mode.

### Compound families (similar word → similar chord)

Ordered briefs collapse same-sound words onto a shared chord. The inverse case is same-family words: stems like `thing` and `one` that grow a small set of prefix compounds (`something`, `anything`, `nothing`, `everything` / `someone`, `anyone`, `everyone`). The words are obviously related — the chords should be too.

Compound families put the stem on a right-hand base chord and let each prefix add **one** left-hand finger. The prefix → finger mapping is fixed across families:

```
some-     L-MID
any-      L-RING
no-       L-PINKY
every-    L-IDX
```

Examples:

```
thing        R-IDX + R-MID + R-RING + R-thumb       (the bare stem)
something    R-base + L-MID
anything     R-base + L-RING
nothing      R-base + L-PINKY
everything   R-base + L-IDX
```

The `one`-family (`someone` / `anyone` / `everyone` — no "noone") rides the same convention on its own R-base chord.

This is the inverse of ordered briefs. The two rules form a matched pair:

```
Same sound   → same chord, different lead finger      (ordered briefs)
Same family  → similar chord, single-finger modifier  (compound families)
```

Both trade some chord-slot economy for memorability. Once the prefix → finger map is in muscle memory, `anything` reads as "thing with the any-finger added", not a separate brief to memorize. New families are cheap to add: pick a base chord and the prefix modifiers are already wired.

Curated alongside ordered briefs in [`src/layout/en/ordered_briefs.rs`](src/layout/en/ordered_briefs.rs); `gen_briefs` reserves the family slots so unordered briefs can't claim them.

## Consonants

Mapped by frequency × measured chord effort. No voicing pairs —
pure speed optimization. The most common consonant (T) gets the
fastest chord (index). Assignments measured on real hands.

```
Fingers     No thumb        +Thumb
──────────────────────────────────────────
I           t               n
R           s               v
P           d               ng
M           r               g
All four    m               sh
M+R         l               th (think)
I+M         k               jh (judge)
I+M+R       dh (the)        ch (church)
I+P         w               zh (measure)
I+R         z               — spare
R+P         y               — spare
M+R+P       h               — spare
M+P         f               — spare
I+R+P       b               — spare
I+M+P       p               — spare
```

15 without thumb + 9 with thumb = 24 consonants. 6 thumb slots spare.

## Vowels

Mapped by frequency onto left hand, same effort ranking:

```
Fingers     Sound           Example
─────────────────────────────────────
I           ʌ  (uh)         but, sofa
R           ɪ  (ih)         sit, kit
P           iː (ee)        see, fleece
M           ɛ  (eh)         bed, dress
All four    uː (oo)        too, goose
M+R         aɪ (eye)       my, price
I+M         æ  (ae)         cat, trap
I+M+R       ɑ  (ah)        father, lot
I+P         ɝ  (er)        her, bird
I+R         oʊ (oh)        go, goat
R+P         eɪ (ay)        say, face
M+R+P       ɔ  (aw)        law, thought
M+P         aʊ (ow)        how, mouth
I+R+P       ʊ  (uh)        book, foot
I+M+P       ɔɪ (oy)        boy, choice
```

4 bits = 15 states = 15 vowels. Complete General American English
coverage.

## Speed

The alternating hand cadence enables continuous flow:

```
word ═══════════════════════════════════════
right    ══K══            ══T══
left           ══AE══
chord          ^K    ^AE        ^T
```

Each hand loads while the other fires. Phonemes overlap. Rolls
provide single-chord output for the 500 most common words.

```
Theoretical maximum:  ~325 WPM (perfect alternation)
Practical estimate:   ~195 WPM (60% efficiency)
With rolls:           ~300 WPM (60% of text is single-chord)
```

For comparison: average typist ~40 WPM, professional ~80 WPM,
court reporter steno ~225 WPM.

## Controls

```
+word -word              (no other key live)        backspace last word
+word +mod -mod          (word held, no finger)     enter number mode (or pristine "zero" on +word +mod -mod -word)
+word +mod -word +chord  (thumb held thru chord)    enter symbol mode and emit a glyph
+mod -mod                (word held, mid-word)      undo last phoneme (or no-op if buffer empty)
```

## The math

```
Phonemes:    39 / 512 slots used (word held)
Rolls:       496 / 496 slots used (word not held)
Suffixes:    15 / 15 left-hand slots
Total:       550 gestures mapped

9 keys. 39 sounds. 500+ words instant. Complete English phoneme
coverage. Zero finger movement.
```

## Architecture

```
CGEventTap (macOS)          key events; only rhe's keys are grabbed, repeats dropped
evdev grab (Linux)          — pre-xkb scancodes, layout-independent
rdev grab (Windows)           low-level keyboard hook
        │
  State machine             word held → per-hand firing
        │                   word not held → all-zero firing (rolls)
        │
   Interpreter              phoneme buffer → dictionary → word
        │                   roll lookup → instant emit
        │                   suffix → backspace + append
        │
 CGEvent (macOS)            inject text into focused application
 uinput + xkb (Linux)       — reverse-map char → scancode+mods under
                              user's active xkb layout (Dvorak/Colemak/…)
                            — Ctrl+Shift+U <hex> Enter fallback for chars
                              outside the active layout (IPA, emoji)
 SendInput (Windows)          Unicode codepoints, any active layout
```

Purely event-driven. No polling, no timers, no key repeat. One
physical key change = one event = one state machine transition.

## Running

```
cargo run --release                         full engine (tray icon on macOS, Linux, Windows)
cargo run --bin gen_briefs                  regenerate roll assignments
cargo run --release --bin gen_ride_alongs   list free morphological ride-alongs for ordered briefs
cargo run --release --bin frequency-scan    sample a corpus, write codepoint frequencies
cargo test                                  verify everything
```

`rhe` takes no subcommands or arguments: running it starts the engine
and the tray icon.

English is the default language. A te reo Māori layout is selected at
compile time (exactly one language per build):

```
cargo install rhe                                            English
cargo install rhe --features lang-mri --no-default-features  Māori
```

The Māori build needs no dictionary (its spelling is 1:1 with its
phonemes), and its symbol layout is still a stub.

The English build needs two data files that are too large for the
crates.io package: `cmudict.dict` (the CMU pronouncing dictionary) and
`en_freq.txt` (word frequencies). The Brown Corpus
(`brown_corpus.txt.zst`) is fetched the same way the first time it is
used. Each file is looked for in `$RHE_DATA_DIR`, then
`$XDG_CACHE_HOME/rhe` (or `~/.cache/rhe`), then `./data` (a source
checkout has all three there), and is otherwise downloaded once into
the cache directory. With no copy and no network, rhe stops with a
message naming the file.

The interactive tutor opens from the tray icon's right-click menu
("Tutor") — no separate CLI subcommand. Three built-in text sources
are picked from that menu:

- **Tutor** — random Wikipedia article extracts, fetched on demand and prefetched while you drill. Reloads every time you click the item.
- **Test Text** — a short curated set of sentences that exercises every drill mode (phoneme, brief, suffix, number, symbol). Same content every time, useful for sanity checks.
- **Brown Corpus** — the Brown University Standard Corpus of Present-Day American English: ~1M words across 500 documents from 1961, the classic baseline NLP corpus. Zstd-compressed, in `data/` of a source checkout; a crates.io install downloads it once into the cache, after which it works offline.

Two additional ways to load your own text into the drill (no menu
needed, just focus the tutor window):

- **Drag-and-drop** a UTF-8 text file onto the tutor — file becomes the new drill source. 16 MiB cap; a random starting sentence is picked so repeated drops on the same file feel fresh.
- **Ctrl+V** pastes the system clipboard as the drill source. Starts at the first line every time, so you can paste a known passage and drill it top-to-bottom. Requires rhe to be passing keys through to the OS (CapsLock-toggled into keyboard mode); if rhe is grabbing the keyboard the Ctrl never reaches the tutor.

### macOS

Requires Accessibility permission. Add your terminal (or the rhe
binary) to System Settings → Privacy & Security → Accessibility.
No sudo needed.

One-time setup — disable the caps lock on-screen indicator and
firmware debounce (requires restart):

```
sudo defaults write /Library/Preferences/FeatureFlags/Domain/UIKit.plist \
    redesigned_text_cursor -dict-add Enabled -bool NO
```

Restart macOS. The caps lock indicator (blue arrow HUD) will no
longer appear, and caps lock responds instantly without the
built-in delay.

`rhe` shows a menu bar item with a right-click menu: mode toggle
(`rhe` ↔ `keyboard`), fallback toggle (`Autospell` ↔ `IPA`), and
`Exit`. Tapping Caps Lock toggles rhe/keyboard mode. OS caps lock
is fully suppressed — rhe strips the alpha-shift flag from every
event, so caps lock only affects rhe's mode, never the OS text
layer. Media keys (volume, brightness, play/pause) pass thru
natively.

### Linux

Grab keyboards via evdev and inject passthru via uinput — the user
running rhe needs read access to `/dev/input/event*` and write access
to `/dev/uinput`. One-time setup:

```
sudo usermod -aG input $USER
echo 'KERNEL=="uinput", GROUP="input", MODE="0660"' \
    | sudo tee /etc/udev/rules.d/99-uinput.rules
sudo udevadm control --reload-rules
sudo modprobe -r uinput && sudo modprobe uinput
```

Log out and back in (or `newgrp input`) for the group change to
apply.

`rhe` shows a tray icon (StatusNotifierItem) with a right-click
menu: mode toggle (`rhe` ↔ `keyboard`), fallback toggle
(`Autospell` ↔ `IPA`), and `Exit`. The tray works out of the box on
KDE, XFCE, Cinnamon, and MATE; on GNOME, install and enable
`gnome-shell-extension-appindicator`. Caps Lock also toggles
rhe/keyboard — a solo press toggles, Caps+Esc quits (the up-edge is
only treated as a solo press if no other key was pressed in between, so
combinations stay available). Unlike on macOS, the caps-lock LED
isn't a reliable indicator here because xkb actively reconciles it
against its own state — the tray icon's color is the visual mode
indicator on Linux.

Fallback mode choices: `Autospell` emits English-approximate ASCII
when a phoneme sequence isn't in the dictionary (any keyboard layout,
any terminal). `IPA` emits raw IPA unicode for every word, bypassing
the dictionary entirely — useful for linguistic work, but unicode
injection goes thru the GTK/Qt/IBus `Ctrl+Shift+U <hex> Enter`
sequence which looks like keyboard gibberish in terminals (`Ctrl+U`
= "kill line" there). Set `RHE_FALLBACK=ipa` to start in IPA mode;
set `RHE_UNICODE_FALLBACK=off` to drop unmapped chars silently
instead of using the Ctrl+Shift+U path.

### Windows

Keys are grabbed with a low-level keyboard hook (rdev) and text is
injected with `SendInput` as Unicode, so any active keyboard layout
works. The left Win key is the word key; it still reaches the OS, so
Win shortcuts keep working. Caps Lock never reaches the OS: a solo
press toggles rhe/keyboard mode. Esc quits rhe, and so does Caps+Esc.
The tray icon carries the same menu as on Linux.

### Debug log

Set `RHE_LOG=1` to write a timestamped line for every chord-key event,
drill step and engine emission to `tutor.log` in the current
directory (`RHE_LOG_PATH` picks another file).

## Roadmap

Done:

- **IOHIDManager driver** (macOS) — raw HID, one event per key change
- **evdev driver** (Linux) — pre-xkb scancode grab + uinput passthru
- **Interactive tutor** — GUI drill window opened from the tray
  menu, with real-time key display, error recovery, brief/phoneme
  mode switching, adaptive cell labels (each cell shows what its
  press would emit in the current chord), and a scrolling sentence
  context line above the target word
- **Frequency-optimized phoneme mapping** — 24 consonants + 15 vowels
  assigned by measured effort × phoneme frequency. No voicing pairs.
- **Roll system** — 496 word rolls ranked by `frequency × phonemes_saved`,
  right-only and two-hand slots ordered by measured effort
- **Suffix system** — 15 left-hand suffixes (-s, -ed, -ing, -ly, etc.)
  ordered by measured effort, inflected forms auto-excluded from rolls
- **Brief generator** — `gen_briefs` with stemming, proper-noun
  exclusion, and a unified greedy pass ranking candidate words by
  `frequency × (phonemes - 1)` against slots sorted by ergonomic
  effort. Writes `src/layout/en/briefs.rs`.
- **Curated candidates file** — `data/brief_candidates.txt` is the
  editable source of truth for which words get briefs. Each line
  carries inline auto-reasons in its comment column: suffix
  decomposition (`+ing→base(freq) defer/keep`), homophone collision,
  sidecar-category exclusion, or ordered-brief slot claim. Comment
  out a line to drop the word; un-comment to bring it back.
  Re-runs of `gen_briefs` refresh ranks/values/reasons but preserve
  user `#`s, custom-added words, and any user notes after a ` ; `
  separator.
- **Sidecar excludes file** — `data/brief_excludes.txt` contains
  categorized word lists (gender, religion, proper nouns by person /
  place, nationality, title, profanity, stage directions, informal
  fragments, number-mode aliases, abbreviations) that auto-`#` the
  matching candidates with `excluded: <category>` reasons. Per-
  category disable by commenting the section header; per-word
  opt-back-in by removing the word from the file. Lets the default
  brief set stay free of statehood / religious / racial / gender
  bias and proper-noun clutter, with each install free to opt back
  in selectively.
- **Homophone collision report** — `gen_briefs` emits
  `data/homophones.txt` every run, listing every CMU phoneme-sequence
  set that has multiple frequency-listed words. Scoped to sets
  reachable via a candidate word so it stays useful, not noisy.
- **Ordered briefs** — chord slots can carry multiple words
  distinguished by which key lands first. 2-way homophones
  (no/know, here/hear, right/write) use symmetric same-finger-per-
  hand split chords; 3-way sets (to/too/two, for/four/fore) use
  single-hand 3- or 4-finger chords with outer-left / outer-right /
  center leads. The mechanism extends beyond homophones to:
  morphological pairs (go/going, have/having, work/working, …),
  unreachable-homophone allocations (peace/piece, weather/whether,
  cell/sell, led/lead, role/roll, site/sight) so the lower-freq
  member is typeable at all, and the spelled-number bundle for
  one/won. Curated in `src/layout/en/ordered_briefs.rs`; the tutor
  brightens the first-down cell so the ordering is obvious at a
  glance.
- **Compound family pattern** — `thing` and its prefix compounds
  (something / anything / nothing / everything) share a base R-only
  chord (R-IDX+R-MID+R-RING+R-thumb), with each prefix modifier
  adding a single left finger: `some-` → L-MID, `any-` → L-RING,
  `no-` → L-PINKY, `every-` → L-IDX. The `one`-family
  (someone/anyone/everyone) extends the same convention. Once the
  prefix→finger map is in muscle memory, every compound is
  reachable with one chord and the family stays mentally unified.
- **Spelled-zero pristine gesture** — `+word +mod` then `-mod -word`
  (any order within each half; number mode entered with no digit
  chord between) emits the spelled "zero". No chord slot consumed;
  the empty-mode-exit case is repurposed as the shortcut. Number-
  form transforms still apply (the emit arms `last_number` so
  L-hand chords can transform to "zeroth" etc.).
- **Linux text output** — libxkbcommon reverse-map + uinput injection
  for Latin output in the user's active layout (Dvorak/Colemak/any),
  with `Ctrl+Shift+U <hex> Enter` fallback for IPA and other unicode
  not representable in the current keymap.
- **Linux engine** — full engine on Linux (evdev grab + uinput
  injection). Solo Caps Lock press toggles rhe enabled/disabled,
  Caps+Esc quits. Esc alone passes thru to the focused app.
- **Cross-platform tray menu** — StatusNotifierItem on Linux / native
  NSStatusItem on macOS via `tray-icon`. Right-click for mode toggle
  (rhe ↔ keyboard), fallback toggle (Autospell ↔ IPA), and exit.
  Fully event-driven: the winit event loop sleeps until a menu click
  or a solo-Caps proxy nudge fires. Caps-lock LED tracks mode on
  macOS (off = rhe, on = keyboard); Linux uses the tray icon's color
  since xkb fights direct LED writes.
- **Random practice text** — tutor pulls Wikipedia article extracts
  via the MediaWiki random-article API, double-buffered: one batch
  serves the current drill while the next prefetches in the
  background, so wraparounds swap instantly. Strips brackets,
  parentheticals, non-ASCII; falls back to the Brown Corpus if the
  fetch fails. Random starting sentence each run.
- **Drag-and-drop custom text** — drop any UTF-8 `.txt` file on the
  tutor window to switch the drill source to that file's lines.
  Capped at 16 MiB per drop so an accidental log-file drop can't OOM
  the tutor; well above any reasonable book length. Complements the
  built-in Test Text and Brown Corpus menu picks for material that
  isn't bundled or auto-fetched.
- **Number mode** — `+word +mod -mod` (mod alone) to enter. Ten home-row +
  inner-index positions (G/H included) map 1-to-1 to digits 0–9;
  mod-variants give symbols (`+`, `-`, `*`, `/`, `%`, etc.). Word
  release commits, then six L-hand chords transform the just-emitted
  integer into spelled cardinal / ordinal / multiplier / group /
  fraction / prefix forms. Multi-finger no-mod chords emit lowercase
  Greek consonants matching symbol-mode placement; multi-finger
  left-hand chords emit brackets + math operators (`[ ] { } < > √ ∞ ∂ ∫`).
  Digits 4 and 5 are also reachable via all-4-right and all-4-left
  chords so inner-index-less hardware (rheboard) works without extra
  keys.
- **Symbol mode** — `+word +mod -word +chord` gesture enters a one-shot
  symbol-typing session. Right hand carries Greek lowercase consonants
  ranked by arXiv math/physics-abstract frequency (λ on the easiest
  chord, β / μ / ρ next, π on the all-4 slap). Left hand carries
  units (`° £ €`), Greek vowels (α ε ι ο υ), and ASCII punctuation
  (`@ # $ ~ ; |` `` ` ``) ranked by general-text frequency × effort.
  Single source of truth at `src/layout/en/symbols.rs`, with a Māori
  stub at `src/layout/mri/symbols.rs` deferred to a future
  native-speaker design pass.
- **Phoneme-mode mod-tap undo** — pressing+releasing mod while word is
  held backspaces one phoneme in the engine and clears the drill's
  errored state. Drill highlights mod as the recovery target when
  errored mid-word; releasing everything still resets the word as
  before.
- **Effort ranking module** — `crate::layout::effort::RANKING` carries
  the empirical chord-shape ergonomic ranking as a `[u8; 15]` const,
  consumed by symbol placement and available for future layout work.
- **frequency-scan binary** — `cargo run --release --bin frequency-scan`
  samples a corpus and writes a sorted CSV of Unicode codepoint
  frequencies. `--source wikipedia` (default) or `--source arxiv` (math
  + physics abstracts). Drives symbol-mode slot prioritization.
- **Six physical layouts** — narrow / medium / wide × right- or
  left-dominant. `CURRENT` in `src/layout/keyboard.rs` picks the
  active one at compile time; the rest of the engine is agnostic.
- **Repository reorg** — user-tunable mappings live under
  `src/layout/`: per language in `en/` and `mri/` (chords, briefs,
  ordered_briefs, suffixes, number_forms, symbols), shared at the
  top (keyboard, numbers, effort); GUI + drill state under
  `src/tutor/` (drill, wiki, ui/compositor + ui/drawing +
  ui/text_rasterizing + ui/theme). Single `theme.rs` is the source
  of truth for every colour. Brief loader and phoneme-dictionary
  loader live at crate root (`src/briefs.rs`, `src/phoneme_dict.rs`)
  — they build runtime tables from the layout/ data, distinct from
  the data itself.

Short-term:

- **Auto chord mapping** — `gen_map` reads bench timings + phoneme
  frequencies and generates `src/chord_map_data.rs` automatically.
  Users run bench, rebuild, mapping is personalized to their hands.
- **Symbol-mode mnemonic transforms** — extend the form-transform
  pipeline (currently `cardinal / ordinal / multiplier / group /
  fraction / prefix` for numbers) with a `Symbol` variant so users
  can type the word `deg` and apply a transform chord to rewrite it
  as `°`. Same shape as number-form transforms but with a glyph
  output and a word-context input. Avoids clobbering English words
  via auto-substitution.
- **Brief generator improvements** — rework the brief-selection
  scoring to (a) exclude natural-split 2-phoneme words where the
  brief gesture equals the phoneme gesture (wasted slot), (b) rank
  chord slots by ergonomic cost (finger count + tendon-conflict
  skip patterns), and (c) match value-ranked words to cost-ranked
  slots pairwise rather than bit-order.
- **Runtime layout switching** — `CURRENT` in `src/layout/keyboard.rs` is
  compile-time; expose a tray-menu picker (or config file) so
  users can swap between the six bundled layouts without
  recompiling.

Longer-term:

- **Full down-order chord slots** — a first cut shipped as "ordered
  briefs" (see Done): we track the *first* key to go down and use
  that to disambiguate between words sharing a chord. The full
  feature would carry the entire down-order permutation so each
  N-finger chord becomes N! slots (2-finger → 2, 3-finger → 6,
  4-finger → 24). Down-edges only — release ordering stays
  unconstrained since users don't control it consciously. Would let
  a single chord shape hold 6+ distinct words ranked by roll order
  rather than just 2.
- **256-bit keymask** — generalize the chord representation from
  9-bit home-row to a full 256-bit HID usage bitmask. Lets users
  bind any chord on any physical key to any action (phoneme, brief,
  digit, custom text, mode switch).
- **User-configurable chord → action map** — config file so power
  users can rewire layouts without rebuilding.
- **Linux layout hot-reload** — detect xkb layout changes at runtime
  (currently the reverse map is built once at startup). Matters if
  the user switches layouts mid-session.
- **libei migration** — replace the Linux uinput path with libei
  (freedesktop emulated-input protocol) once it stabilizes across
  major compositors. Cleaner text injection, no xkb reverse-map
  dance.

## Building

```
cargo build --release
cargo test
```

## On building this with an LLM

Most commits in this repo land with `Co-Authored-By: Claude Opus`. That tag is the conventional disclosure, but it doesn't quite capture what's going on.

The structural thing first: wisdom needs stakes and continuity, and an LLM has neither. Knowledge is storable — text in, text out — so a model trained on enough of it ends up with broad pattern access. Wisdom is what happens when a continuous self is *shaped by consequences over time*. Claude doesn't have a continuous self. Each conversation starts fresh. Nothing it says has cost. It can't have a hunch ripen, can't get burned and remember, can't accumulate the kind of taste that comes from living with its own bad calls.

The closest human analogy is the brilliant prodigy who's read every book but lived thru nothing. They can quote every wise person but don't know what to do when their parent dies, when they fall in love, when they fail at something they cared about. The knowledge is in there; it just hasn't been metabolized into judgment by being a person who needed it.

Which makes the collaboration asymmetric in a useful way. I bring vision, judgment, and the willingness to live with bad calls. Claude brings:

- **Consistency at scale.** Applying "exclude gendered terms" across 54 words in `data/brief_excludes.txt` is 30 seconds of LLM time vs. an hour of mine, plus the miss on `gentleman` because it slipped past the obvious `he/him/his` cluster. The convention is mine; the per-word execution is Claude's.
- **Unbiased categorization.** Default-excluding proper nouns and gendered titles isn't itself neutral, but the categorization is. An LLM treats `kim`, `jane`, `daniel`, and `william` the same way — no curator's blind spots about whose names "feel like proper nouns." The brief set is fairer because a tireless outsider helped curate it, not because I'm careful.
- **Mechanical cleanup.** The 44-file doc-comment unwrap, the `preferences/` → `layout/` rename touching ~50 files, the `table_gen.rs` → `phoneme_dict.rs` rename plus parser dedupe — the kind of work I'd put off forever. With Claude they happen the moment I notice them.
- **A second pair of eyes on judgment calls.** When I rewrite an interpreter branch, Claude catches that the spelled-zero change broke `ordinal_not_triggered_after_symbol` because of a `last_number` flag interaction. The bug is mine; the fast feedback is the LLM's.

A strange consequence of all this: an LLM can *sound* wise without being wise. It can recite what wise people said with high fidelity. The way I tell the difference is by my own taste — the words alone don't transmit the substance. So our exchanges are asymmetric in a precise way: Claude supplies pattern, I supply taste. Whether what it says is *good* is mostly a function of my judgment on its output. The pattern-recognition is real. The caring isn't. And caring is most of what wisdom is.

Also worth flagging — "infinite knowledge" overshoots. LLMs don't have perfect recall; they reconstruct probabilistically and will confidently confabulate when reaching past coverage. It's broad pattern access, not encyclopedic memory. The hole-shapes are different from a human's, which is why an LLM is useful as a *complement* rather than a replacement.

So: not co-authored in the way two engineers co-author a paper. More like… built with a tireless assistant that never gets tired and never has an agenda but also won't stop me from making a questionable choice when I want to. The project is what it is because of choices I made; it's *finished* — unified, unbiased, clean — because Claude carried the pattern across.

If you're building something opinionated and have a clear vision but limited tolerance for the mechanical work of seeing it thru, an LLM is a force multiplier that conventional automation can't match. It applies pattern. It outlines tradeoffs. It catches consistency bugs. It doesn't decide what matters — and treating it as if it could is how projects end up with the *texture* of wisdom but not the substance.

## License

[Mozilla Public License 2.0](LICENSE)
