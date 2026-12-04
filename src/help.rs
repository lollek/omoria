#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HelpLine {
    pub row: libc::c_int,
    pub text: &'static str,
}

const COMMAND_HELP: &[HelpLine] = &[
    HelpLine {
        row: 1,
        text: " Movement keys: hjklyubn. Dot to wait one turn. ~ means a direction. Hold shift to run   ",
    },
    HelpLine {
        row: 4,
        text: " a     Aim projectile         | A     Aim (throw) an item    |^A     Special abilities      |M-A    Armor (manual)         ",
    },
    HelpLine {
        row: 5,
        text: " c ~   Close a door           | C     Display character      |^C     Quit the game          |M-C    Class restrictions     ",
    },
    HelpLine {
        row: 6,
        text: " d     Drop an item           | D ~   Disarm a trap/chest    |^D     Show game date         |M-D    (Nothing)              ",
    },
    HelpLine {
        row: 7,
        text: " e     (Nothing)              | E     Eat some food          |^E     (Nothing               |M-E    Experience (manual)    ",
    },
    HelpLine {
        row: 8,
        text: " f ~   Force / bash           | F     Fill lamp with oil     |^F     (Nothing               |M-F    (Nothing)              ",
    },
    HelpLine {
        row: 9,
        text: " g     Pick up an item        | G     (Nothing)              |^G     (Nothing)              |M-G    (Nothing)              ",
    },
    HelpLine {
        row: 10,
        text: " i     Inventory list         | I     Inven of one item type |^I     Use instrument         |M-I    Inventory list (old)   ",
    },
    HelpLine {
        row: 11,
        text: " m     Magic / Music / Monk   | M     (Nothing)              |^M     (Nothing)              |M-M    Show manual            ",
    },
    HelpLine {
        row: 12,
        text: " o ~   Open a door or chest   | O     (Nothing)              |^O     (Nothing               |M-O    (Nothing)              ",
    },
    HelpLine {
        row: 13,
        text: " p     Prayer / Play          | P     Print spell list       |^P     Print last messages    |M-P    (Nothing)              ",
    },
    HelpLine {
        row: 14,
        text: " q     Quaff a potion         | Q     See current quest      |^Q     (Nothing               |M-Q    (Nothing)              ",
    },
    HelpLine {
        row: 15,
        text: " r     Read a scroll          | R     Rest for a while       |^R     Redraw the screen      |M-R    Toggle terse mode      ",
    },
    HelpLine {
        row: 16,
        text: " s     Search for hidden doors| S     Search mode            |^S ~   Spike a door           |M-S    Save and quit          ",
    },
    HelpLine {
        row: 17,
        text: " t     Take off an item       | T ~   Tunnel                 |^T     (Nothing)              |M-T    Show real world time   ",
    },
    HelpLine {
        row: 18,
        text: " v     Version and credits    | V     (Nothing)              |^V     (Nothing               |M-V    Toggle combat calcs    ",
    },
    HelpLine {
        row: 19,
        text: " w     Wear/Wield an item     | W     (Nothing)              |^W     (Nothing)              |M-W    Weapons (manual)       ",
    },
    HelpLine {
        row: 20,
        text: " x     Exchange weapon        | X     Toggle light source    |^X     Examine a direction    |M-X    (Nothing)              ",
    },
    HelpLine {
        row: 21,
        text: " z     Zap a wand             | Z     Zap a staff            |^Z     (Nothing               |M-Z    (Nothing)              ",
    },
    HelpLine {
        row: 22,
        text: " <     Go up an up-staircase  | >     Go down a down-staircase",
    },
    HelpLine {
        row: 23,
        text: " /     Identify a character   | ?     Display this panel      ",
    },
];

const SHOP_HELP: &[HelpLine] = &[
    HelpLine {
        row: 1,
        text: "Directory of Shops:                                ",
    },
    HelpLine {
        row: 3,
        text: "     A   Alchemy Shop                M   Magic Shop",
    },
    HelpLine {
        row: 4,
        text: "     B   Bank                        P   Trading Post",
    },
    HelpLine {
        row: 5,
        text: "     C   Casino                      Q   Questor's Home",
    },
    HelpLine {
        row: 6,
        text: "     D   All-Nite Deli               R   Armory",
    },
    HelpLine {
        row: 7,
        text: "     G   General Store               T   Temple",
    },
    HelpLine {
        row: 8,
        text: "     I   Inn                         U   Music Shop",
    },
    HelpLine {
        row: 9,
        text: "     J   Gem Shop                    W   Weapon Smith",
    },
    HelpLine {
        row: 10,
        text: "     L   Library                     X   Money Exchange",
    },
    HelpLine {
        row: 11,
        text: "     +   Unknown",
    },
];

const TOWN_IDENTIFICATIONS: &[(u8, &str)] = &[
    (b'#', "# - A stone wall."),
    (b'+', "+ - Entrance to a building."),
    (b'.', ". - Ground."),
    (b'>', "> - A down staircase."),
    (b'p', "p - A townsperson."),
    (b'A', "A - Alchemy Shop."),
    (b'B', "B - First Moria National Bank."),
    (b'C', "C - Casino."),
    (b'D', "D - All-Nite Deli"),
    (b'G', "G - General Store."),
    (b'I', "I - Inn."),
    (b'J', "J - Gem and Jewelry Store."),
    (b'L', "L - Library."),
    (b'M', "M - Magic Shop."),
    (b'N', "N - Insurance Shop."),
    (b'P', "P - Trading Post."),
    (b'Q', "Q - Home of the Questor."),
    (b'R', "R - Armory."),
    (b'T', "T - Temple."),
    (b'U', "U - Music Shop."),
    (b'W', "W - Weapon Smith."),
    (b'X', "X - Money Exchange."),
];

const DUNGEON_IDENTIFICATIONS: &[(u8, &str)] = &[
    (b' ', "  - An open pit."),
    (b'!', "! - A potion."),
    (b'"', "\" - An amulet, periapt, or necklace."),
    (b'#', "# - A stone wall."),
    (b'$', "$ - Treasure."),
    (b'%', "% - A musical instrument or song book."),
    (b'&', "& - Treasure chest."),
    (b'\'', "' - An open door."),
    (b'(', "( - Soft armor."),
    (b')', ") - A shield."),
    (b'*', "* - Gems or Jewelry."),
    (b'+', "+ - A closed door."),
    (b',', ", - Food or mushroom patch."),
    (b'-', "- - A wand"),
    (b'.', ". - Floor."),
    (b'/', "/ - A pole weapon."),
    (b':', ": - Rubble."),
    (b';', "; - A loose rock."),
    (b'<', "< - An up staircase."),
    (b'=', "= - A ring."),
    (b'>', "> - A down staircase."),
    (b'?', "? - A scroll."),
    (b'A', "A - Giant Ant Lion."),
    (b'B', "B - Demon."),
    (b'C', "C - Gelentanious Cube."),
    (b'D', "D - An Ancient Dragon (Beware)."),
    (b'E', "E - Elemental."),
    (b'F', "F - Giant Fly or Faerie Dragon."),
    (b'G', "G - Ghost."),
    (b'H', "H - Hobgoblin."),
    (b'J', "J - Jelly."),
    (b'K', "K - Killer Beetle."),
    (b'L', "L - Lich."),
    (b'M', "M - Mummy."),
    (b'N', "N - Nymph"),
    (b'O', "O - Ooze."),
    (b'P', "P - Giant humanoid."),
    (b'Q', "Q - Quylthulg (Pulsing Flesh Mound)."),
    (b'R', "R - Reptile."),
    (b'S', "S - Giant Scorpion/Sandgorgon."),
    (b'T', "T - Troll."),
    (b'U', "U - Umber Hulk."),
    (b'V', "V - Vampire."),
    (b'W', "W - Wight or Wraith."),
    (b'X', "X - Xorn."),
    (b'Y', "Y - Yeti."),
    (b'Z', "Z - Nazgul"),
    (b'[', "[ - Hard armor."),
    (b'\\', "\\ - A hafted weapon."),
    (b']', "] - Misc. armor."),
    (b'^', "^ - A trap."),
    (b'_', "_ - A staff."),
    (b'`', "` - Water."),
    (b'a', "a - Amphibian."),
    (b'b', "b - Giant Bat."),
    (b'c', "c - Insect."),
    (b'd', "d - Dragon."),
    (b'e', "e - Floating Eye."),
    (b'f', "f - Fish."),
    (b'g', "g - Golem."),
    (b'h', "h - Harpy."),
    (b'i', "i - Icky Thing."),
    (b'j', "j - Canine."),
    (b'k', "k - Kobold."),
    (b'l', "l - Giant Lice."),
    (b'm', "m - Mold."),
    (b'n', "n - Naga."),
    (b'o', "o - Orc or Ogre."),
    (b'p', "p - Person (Humanoid)."),
    (b'q', "q - Quasit."),
    (b'r', "r - Rodent."),
    (b's', "s - Skeleton."),
    (b't', "t - Giant tick."),
    (b'v', "v - Swirling Vapor."),
    (b'w', "w - Worm(s)."),
    (b'x', "x - Spider."),
    (b'y', "y - Yeek."),
    (b'z', "z - Zombie."),
    (b'{', "{ - Arrow, bolt, or bullet."),
    (b'|', "| - A sword or dagger."),
    (b'}', "} - Bow, crossbow, or sling."),
    (b'~', "~ - Miscellaneous item."),
];

const WATER_IDENTIFICATIONS: &[(u8, &str)] = &[
    (b'a', "a  - Amphibian."),
    (b'f', "f  - Fish."),
    (b'l', "l  - Leach."),
    (b'm', "m  - Man-o-War."),
    (b'w', "w  - Kelp."),
    (b'C', "C  - Alligator or Crocodile."),
    (b'D', "D  - Dinosaur."),
    (b'H', "H  - Hippo."),
    (b'R', "R  - Remora."),
    (b'S', "S  - Shark."),
];

pub mod interop;

pub fn help_page_lines(page: usize) -> Option<&'static [HelpLine]> {
    match page {
        0 => Some(COMMAND_HELP),
        1 => Some(SHOP_HELP),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HelpKind {
    Guidance,
    Command,
    Shop,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct HelpEntry {
    kind: HelpKind,
    key: String,
    description: String,
}

fn help_entries() -> Vec<HelpEntry> {
    let mut entries = vec![HelpEntry {
        kind: HelpKind::Guidance,
        key: "Movement".to_owned(),
        description: COMMAND_HELP[0].text.trim().to_owned(),
    }];
    for line in &COMMAND_HELP[1..] {
        for column in line.text.split('|') {
            let column = column.trim();
            let (key, rest) = column
                .split_once(' ')
                .expect("command help entry has a description");
            let rest = rest.trim_start();
            let (key, description) = if let Some(description) = rest.strip_prefix("~ ") {
                (format!("{key} ~"), description.trim_start())
            } else {
                (key.to_owned(), rest)
            };
            entries.push(HelpEntry {
                kind: HelpKind::Command,
                key,
                description: description.trim().to_owned(),
            });
        }
    }
    for line in &SHOP_HELP[1..] {
        let mut columns = line
            .text
            .split("  ")
            .map(str::trim)
            .filter(|part| !part.is_empty());
        while let Some(key) = columns.next() {
            let description = columns.next().expect("shop help entry has a description");
            entries.push(HelpEntry {
                kind: HelpKind::Shop,
                key: key.to_owned(),
                description: description.to_owned(),
            });
        }
    }
    entries
}

fn search_help(query: &str) -> Vec<HelpEntry> {
    let query = query.to_ascii_lowercase();
    let mut matches: Vec<_> = help_entries()
        .into_iter()
        .filter_map(|entry| {
            let description = entry.description.to_ascii_lowercase();
            let mut chars = description.chars();
            let matches = query.chars().all(|wanted| chars.any(|ch| ch == wanted));
            matches.then_some((!description.contains(&query), entry))
        })
        .collect();
    matches.sort_by_key(|(fuzzy, _)| *fuzzy);
    matches.into_iter().map(|(_, entry)| entry).collect()
}

const SEARCH_PREFIX: &str = "Search: ";
const SEARCH_PAGE_SIZE: usize = crate::layout::CLASSIC_MIN_ROWS as usize - 4;
const SEARCH_QUERY_LIMIT: usize =
    crate::layout::CLASSIC_MIN_COLS as usize - SEARCH_PREFIX.len() - 1;
const SEARCH_RESIZE: i32 = -2;

#[derive(Default)]
struct HelpSearch {
    query: String,
    page: usize,
}

impl HelpSearch {
    fn handle_key(&mut self, key: i32) -> bool {
        match key {
            27 => return true,
            8 | 127 => {
                self.query.pop();
                self.page = 0;
            }
            key if key == crate::key_translation::KEY_PAGE_UP as i32 => {
                self.page = self.page.saturating_sub(1);
            }
            key if key == crate::key_translation::KEY_PAGE_DOWN as i32 => {
                let count = search_help(&self.query).len();
                if (self.page + 1) * SEARCH_PAGE_SIZE < count {
                    self.page += 1;
                }
            }
            32..=126 if self.query.len() < SEARCH_QUERY_LIMIT => {
                self.query.push(key as u8 as char);
                self.page = 0;
            }
            SEARCH_RESIZE => {}
            _ => {}
        }
        false
    }

    fn frame(&self) -> Vec<String> {
        let matches = search_help(&self.query);
        let pages = matches.len().max(1).div_ceil(SEARCH_PAGE_SIZE);
        let mut lines = vec![
            format!("{}{}", SEARCH_PREFIX, self.query),
            "Type to search  |  Backspace: edit  |  Page Up/Down: browse  |  Esc: close".to_owned(),
        ];
        if matches.is_empty() {
            lines.push("No matches".to_owned());
        } else {
            lines.extend(
                matches
                    .iter()
                    .skip(self.page * SEARCH_PAGE_SIZE)
                    .take(SEARCH_PAGE_SIZE)
                    .map(|entry| {
                        let label = match entry.kind {
                            HelpKind::Guidance => "Guide",
                            HelpKind::Command => "Key",
                            HelpKind::Shop => "Map symbol",
                        };
                        format!("{:<10} {:<8} {}", label, entry.key, entry.description)
                    }),
            );
        }
        lines.push(format!(
            "Page {}/{}  ({} matches)",
            self.page + 1,
            pages,
            matches.len()
        ));
        lines
    }
}

extern "C" {
    fn inkey_help() -> libc::c_int;
}

pub fn show_search() {
    run_search_with(|| unsafe { inkey_help() }, draw_search);
}

fn run_search_with(mut read_key: impl FnMut() -> i32, mut draw: impl FnMut(&HelpSearch)) {
    let mut screen = HelpSearch::default();
    loop {
        draw(&screen);
        if screen.handle_key(read_key()) {
            break;
        }
    }
}

fn draw_search(screen: &HelpSearch) {
    crate::ncurses::clear();
    for (row, line) in screen.frame().iter().enumerate() {
        crate::ncurses::mvaddstr(row as i32, 0, line);
    }
    crate::ncurses::mov(0, (SEARCH_PREFIX.len() + screen.query.len()) as i32);
}

#[cfg(test)]
pub(crate) fn draw_search_for_test(query: &str) {
    draw_search(&HelpSearch {
        query: query.to_owned(),
        page: 0,
    });
}

pub fn ident_char_description(environment: u8, character: u8) -> Option<&'static str> {
    if character == b'@' {
        return None;
    }

    let (entries, fallback) = match environment {
        b't' => (TOWN_IDENTIFICATIONS, "Not normally used."),
        b'd' => (DUNGEON_IDENTIFICATIONS, "Not Used."),
        b'w' => (WATER_IDENTIFICATIONS, "Not Used."),
        _ => return None,
    };

    Some(
        entries
            .iter()
            .find(|(key, _)| *key == character)
            .map(|(_, description)| *description)
            .unwrap_or(fallback),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_individual_commands_and_shop_symbols() {
        let picked = search_help("pick");
        assert!(picked.iter().any(|entry| {
            entry.kind == HelpKind::Command
                && entry.key == "g"
                && entry.description == "Pick up an item"
        }));
        let alchemy = search_help("alc");
        assert!(alchemy.iter().any(|entry| {
            entry.kind == HelpKind::Shop && entry.key == "A" && entry.description == "Alchemy Shop"
        }));
    }

    #[test]
    fn search_is_case_insensitive_and_matches_subsequences() {
        assert_eq!(search_help("PiCk"), search_help("pick"));
        assert!(search_help("pku")
            .iter()
            .any(|entry| { entry.key == "g" && entry.description == "Pick up an item" }));
        assert!(search_help("zzzzzzzz").is_empty());
    }

    #[test]
    fn empty_query_includes_distinct_entries_from_both_pages() {
        let entries = search_help("");
        for (key, description) in [
            ("g", "Pick up an item"),
            ("G", "(Nothing)"),
            ("^G", "(Nothing)"),
            ("M-G", "(Nothing)"),
            ("c ~", "Close a door"),
            ("A", "Alchemy Shop"),
            ("+", "Unknown"),
        ] {
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.key == key && entry.description == description),
                "missing {}: {}",
                key,
                description
            );
        }
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.kind == HelpKind::Shop)
                .count(),
            17
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.kind == HelpKind::Command)
                .count(),
            COMMAND_HELP[1..]
                .iter()
                .map(|line| line.text.split('|').count())
                .sum::<usize>()
        );
    }

    #[test]
    fn search_screen_edits_pages_and_closes_without_losing_query() {
        let mut screen = HelpSearch::default();
        let first = screen.frame();
        assert!(first.iter().any(|line| line.contains("Page 1/")));
        assert!(!screen.handle_key(crate::key_translation::KEY_PAGE_DOWN as i32));
        assert!(screen.frame().iter().any(|line| line.contains("Page 2/")));
        for key in b"pick " {
            assert!(!screen.handle_key(*key as i32));
        }
        assert!(!screen.handle_key(127));
        assert_eq!(screen.query, "pick");
        assert_eq!(screen.page, 0);
        assert!(screen
            .frame()
            .iter()
            .any(|line| line.contains("g") && line.contains("Pick up an item")));
        assert!(!screen.handle_key(-2));
        assert_eq!(screen.query, "pick");
        assert!(screen.handle_key(27));
    }

    #[test]
    fn search_screen_shows_no_results_and_fits_minimum_terminal() {
        let mut screen = HelpSearch::default();
        for key in b"zzzzzzzz" {
            screen.handle_key(*key as i32);
        }
        let frame = screen.frame();
        assert!(frame.iter().any(|line| line.contains("No matches")));
        assert!(frame.len() <= crate::layout::CLASSIC_MIN_ROWS as usize);
        assert!(frame
            .iter()
            .all(|line| line.len() < crate::layout::CLASSIC_MIN_COLS as usize));
    }

    #[test]
    fn search_loop_redraws_after_edit_and_resize_before_closing() {
        let mut keys = [b'p' as i32, b'i' as i32, -2, 127, 27].iter();
        let mut frames = Vec::new();
        run_search_with(
            || *keys.next().expect("unexpected extra input"),
            |screen| frames.push(screen.frame()),
        );
        assert_eq!(
            frames
                .iter()
                .map(|frame| frame[0].as_str())
                .collect::<Vec<_>>(),
            [
                "Search: ",
                "Search: p",
                "Search: pi",
                "Search: pi",
                "Search: p"
            ]
        );
    }

    #[test]
    fn help_pages_match_legacy_text_and_rows() {
        let commands = [
            (
                1,
                " Movement keys: hjklyubn. Dot to wait one turn. ~ means a direction. Hold shift to run   ",
            ),
            (
                4,
                " a     Aim projectile         | A     Aim (throw) an item    |^A     Special abilities      |M-A    Armor (manual)         ",
            ),
            (
                5,
                " c ~   Close a door           | C     Display character      |^C     Quit the game          |M-C    Class restrictions     ",
            ),
            (
                6,
                " d     Drop an item           | D ~   Disarm a trap/chest    |^D     Show game date         |M-D    (Nothing)              ",
            ),
            (
                7,
                " e     (Nothing)              | E     Eat some food          |^E     (Nothing               |M-E    Experience (manual)    ",
            ),
            (
                8,
                " f ~   Force / bash           | F     Fill lamp with oil     |^F     (Nothing               |M-F    (Nothing)              ",
            ),
            (
                9,
                " g     Pick up an item        | G     (Nothing)              |^G     (Nothing)              |M-G    (Nothing)              ",
            ),
            (
                10,
                " i     Inventory list         | I     Inven of one item type |^I     Use instrument         |M-I    Inventory list (old)   ",
            ),
            (
                11,
                " m     Magic / Music / Monk   | M     (Nothing)              |^M     (Nothing)              |M-M    Show manual            ",
            ),
            (
                12,
                " o ~   Open a door or chest   | O     (Nothing)              |^O     (Nothing               |M-O    (Nothing)              ",
            ),
            (
                13,
                " p     Prayer / Play          | P     Print spell list       |^P     Print last messages    |M-P    (Nothing)              ",
            ),
            (
                14,
                " q     Quaff a potion         | Q     See current quest      |^Q     (Nothing               |M-Q    (Nothing)              ",
            ),
            (
                15,
                " r     Read a scroll          | R     Rest for a while       |^R     Redraw the screen      |M-R    Toggle terse mode      ",
            ),
            (
                16,
                " s     Search for hidden doors| S     Search mode            |^S ~   Spike a door           |M-S    Save and quit          ",
            ),
            (
                17,
                " t     Take off an item       | T ~   Tunnel                 |^T     (Nothing)              |M-T    Show real world time   ",
            ),
            (
                18,
                " v     Version and credits    | V     (Nothing)              |^V     (Nothing               |M-V    Toggle combat calcs    ",
            ),
            (
                19,
                " w     Wear/Wield an item     | W     (Nothing)              |^W     (Nothing)              |M-W    Weapons (manual)       ",
            ),
            (
                20,
                " x     Exchange weapon        | X     Toggle light source    |^X     Examine a direction    |M-X    (Nothing)              ",
            ),
            (
                21,
                " z     Zap a wand             | Z     Zap a staff            |^Z     (Nothing               |M-Z    (Nothing)              ",
            ),
            (22, " <     Go up an up-staircase  | >     Go down a down-staircase"),
            (23, " /     Identify a character   | ?     Display this panel      "),
        ];
        let shops = [
            (1, "Directory of Shops:                                "),
            (3, "     A   Alchemy Shop                M   Magic Shop"),
            (4, "     B   Bank                        P   Trading Post"),
            (5, "     C   Casino                      Q   Questor's Home"),
            (6, "     D   All-Nite Deli               R   Armory"),
            (7, "     G   General Store               T   Temple"),
            (8, "     I   Inn                         U   Music Shop"),
            (9, "     J   Gem Shop                    W   Weapon Smith"),
            (
                10,
                "     L   Library                     X   Money Exchange",
            ),
            (11, "     +   Unknown"),
        ];

        assert_eq!(
            help_page_lines(0)
                .expect("command help page")
                .iter()
                .map(|line| (line.row, line.text))
                .collect::<Vec<_>>(),
            commands
        );
        assert_eq!(
            help_page_lines(1)
                .expect("shop help page")
                .iter()
                .map(|line| (line.row, line.text))
                .collect::<Vec<_>>(),
            shops
        );
        assert!(help_page_lines(2).is_none());
    }

    #[test]
    fn ident_char_lookup_matches_legacy_descriptions() {
        let cases = [
            (b't', b'#', Some("# - A stone wall.")),
            (b't', b'+', Some("+ - Entrance to a building.")),
            (b't', b'.', Some(". - Ground.")),
            (b't', b'>', Some("> - A down staircase.")),
            (b't', b'p', Some("p - A townsperson.")),
            (b't', b'A', Some("A - Alchemy Shop.")),
            (b't', b'B', Some("B - First Moria National Bank.")),
            (b't', b'C', Some("C - Casino.")),
            (b't', b'D', Some("D - All-Nite Deli")),
            (b't', b'G', Some("G - General Store.")),
            (b't', b'I', Some("I - Inn.")),
            (b't', b'J', Some("J - Gem and Jewelry Store.")),
            (b't', b'L', Some("L - Library.")),
            (b't', b'M', Some("M - Magic Shop.")),
            (b't', b'N', Some("N - Insurance Shop.")),
            (b't', b'P', Some("P - Trading Post.")),
            (b't', b'Q', Some("Q - Home of the Questor.")),
            (b't', b'R', Some("R - Armory.")),
            (b't', b'T', Some("T - Temple.")),
            (b't', b'U', Some("U - Music Shop.")),
            (b't', b'W', Some("W - Weapon Smith.")),
            (b't', b'X', Some("X - Money Exchange.")),
            (b'd', b' ', Some("  - An open pit.")),
            (b'd', b'!', Some("! - A potion.")),
            (b'd', b'"', Some("\" - An amulet, periapt, or necklace.")),
            (b'd', b'#', Some("# - A stone wall.")),
            (b'd', b'$', Some("$ - Treasure.")),
            (b'd', b'%', Some("% - A musical instrument or song book.")),
            (b'd', b'&', Some("& - Treasure chest.")),
            (b'd', b'\'', Some("' - An open door.")),
            (b'd', b'(', Some("( - Soft armor.")),
            (b'd', b')', Some(") - A shield.")),
            (b'd', b'*', Some("* - Gems or Jewelry.")),
            (b'd', b'+', Some("+ - A closed door.")),
            (b'd', b',', Some(", - Food or mushroom patch.")),
            (b'd', b'-', Some("- - A wand")),
            (b'd', b'.', Some(". - Floor.")),
            (b'd', b'/', Some("/ - A pole weapon.")),
            (b'd', b':', Some(": - Rubble.")),
            (b'd', b';', Some("; - A loose rock.")),
            (b'd', b'<', Some("< - An up staircase.")),
            (b'd', b'=', Some("= - A ring.")),
            (b'd', b'>', Some("> - A down staircase.")),
            (b'd', b'?', Some("? - A scroll.")),
            (b'd', b'A', Some("A - Giant Ant Lion.")),
            (b'd', b'B', Some("B - Demon.")),
            (b'd', b'C', Some("C - Gelentanious Cube.")),
            (b'd', b'D', Some("D - An Ancient Dragon (Beware).")),
            (b'd', b'E', Some("E - Elemental.")),
            (b'd', b'F', Some("F - Giant Fly or Faerie Dragon.")),
            (b'd', b'G', Some("G - Ghost.")),
            (b'd', b'H', Some("H - Hobgoblin.")),
            (b'd', b'J', Some("J - Jelly.")),
            (b'd', b'K', Some("K - Killer Beetle.")),
            (b'd', b'L', Some("L - Lich.")),
            (b'd', b'M', Some("M - Mummy.")),
            (b'd', b'N', Some("N - Nymph")),
            (b'd', b'O', Some("O - Ooze.")),
            (b'd', b'P', Some("P - Giant humanoid.")),
            (b'd', b'Q', Some("Q - Quylthulg (Pulsing Flesh Mound).")),
            (b'd', b'R', Some("R - Reptile.")),
            (b'd', b'S', Some("S - Giant Scorpion/Sandgorgon.")),
            (b'd', b'T', Some("T - Troll.")),
            (b'd', b'U', Some("U - Umber Hulk.")),
            (b'd', b'V', Some("V - Vampire.")),
            (b'd', b'W', Some("W - Wight or Wraith.")),
            (b'd', b'X', Some("X - Xorn.")),
            (b'd', b'Y', Some("Y - Yeti.")),
            (b'd', b'Z', Some("Z - Nazgul")),
            (b'd', b'[', Some("[ - Hard armor.")),
            (b'd', b'\\', Some("\\ - A hafted weapon.")),
            (b'd', b']', Some("] - Misc. armor.")),
            (b'd', b'^', Some("^ - A trap.")),
            (b'd', b'_', Some("_ - A staff.")),
            (b'd', b'`', Some("` - Water.")),
            (b'd', b'a', Some("a - Amphibian.")),
            (b'd', b'b', Some("b - Giant Bat.")),
            (b'd', b'c', Some("c - Insect.")),
            (b'd', b'd', Some("d - Dragon.")),
            (b'd', b'e', Some("e - Floating Eye.")),
            (b'd', b'f', Some("f - Fish.")),
            (b'd', b'g', Some("g - Golem.")),
            (b'd', b'h', Some("h - Harpy.")),
            (b'd', b'i', Some("i - Icky Thing.")),
            (b'd', b'j', Some("j - Canine.")),
            (b'd', b'k', Some("k - Kobold.")),
            (b'd', b'l', Some("l - Giant Lice.")),
            (b'd', b'm', Some("m - Mold.")),
            (b'd', b'n', Some("n - Naga.")),
            (b'd', b'o', Some("o - Orc or Ogre.")),
            (b'd', b'p', Some("p - Person (Humanoid).")),
            (b'd', b'q', Some("q - Quasit.")),
            (b'd', b'r', Some("r - Rodent.")),
            (b'd', b's', Some("s - Skeleton.")),
            (b'd', b't', Some("t - Giant tick.")),
            (b'd', b'v', Some("v - Swirling Vapor.")),
            (b'd', b'w', Some("w - Worm(s).")),
            (b'd', b'x', Some("x - Spider.")),
            (b'd', b'y', Some("y - Yeek.")),
            (b'd', b'z', Some("z - Zombie.")),
            (b'd', b'{', Some("{ - Arrow, bolt, or bullet.")),
            (b'd', b'|', Some("| - A sword or dagger.")),
            (b'd', b'}', Some("} - Bow, crossbow, or sling.")),
            (b'd', b'~', Some("~ - Miscellaneous item.")),
            (b'w', b'a', Some("a  - Amphibian.")),
            (b'w', b'f', Some("f  - Fish.")),
            (b'w', b'l', Some("l  - Leach.")),
            (b'w', b'm', Some("m  - Man-o-War.")),
            (b'w', b'w', Some("w  - Kelp.")),
            (b'w', b'C', Some("C  - Alligator or Crocodile.")),
            (b'w', b'D', Some("D  - Dinosaur.")),
            (b'w', b'H', Some("H  - Hippo.")),
            (b'w', b'R', Some("R  - Remora.")),
            (b'w', b'S', Some("S  - Shark.")),
        ];

        for (environment, character, expected) in cases {
            assert_eq!(
                ident_char_description(environment, character),
                expected,
                "environment {:?}, character {:?}",
                environment as char,
                character as char
            );
        }
    }

    #[test]
    fn ident_char_lookup_preserves_dynamic_and_default_responses() {
        assert_eq!(
            ident_char_description(b't', b'@'),
            None,
            "the player marker is rendered from the current character name in C"
        );
        assert_eq!(
            ident_char_description(b't', b'?'),
            Some("Not normally used.")
        );
        assert_eq!(ident_char_description(b'd', b'@'), None);
        assert_eq!(ident_char_description(b'd', b'\0'), Some("Not Used."));
        assert_eq!(ident_char_description(b'w', b'@'), None);
        assert_eq!(ident_char_description(b'w', b'\0'), Some("Not Used."));
        assert_eq!(ident_char_description(b'x', b'?'), None);
    }
}
