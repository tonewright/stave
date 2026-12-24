// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conditions made at random in every spelling, held to a plain walk of what each says at every state.

use std::collections::BTreeMap;

use stave_condition::{read, renamed, spell, Choices, Named};

const OPTIONS: [(&str, &[(&str, i32)]); 4] = [
    ("Hair", &[("Short", 0), ("Long Hair", 1), ("tied", 5)]),
    ("hat", &[("on", 1), ("off", 0)]),
    ("belt", &[("off", 3), ("on", 0)]),
    ("tone", &[("is", -2), ("low", 0), ("mid", 1), ("high", 2), ("top", 7)]),
];
const FREE: [&str; 2] = ["$size", "\\a\\b\\menu"];

struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % most
    }

    fn one<T: Copy>(&mut self, among: &[T]) -> T {
        among[self.below(among.len())]
    }
}

enum Said {
    Term(String, &'static str, Vec<i32>),
    Not(Box<Said>),
    All(Vec<Said>),
    Any(Vec<Said>),
    Never,
}

impl Said {
    fn holds(&self, state: &BTreeMap<String, i32>) -> bool {
        match self {
            Said::Term(variable, how, values) => {
                let (at, value) = (state[&variable.to_ascii_lowercase()], values[0]);
                match *how {
                    "in" => values.contains(&at),
                    "<" => at < value,
                    "<=" => at <= value,
                    ">" => at > value,
                    ">=" => at >= value,
                    _ => at == value,
                }
            }
            Said::Not(inner) => !inner.holds(state),
            Said::All(each) => each.iter().all(|said| said.holds(state)),
            Said::Any(each) => each.iter().any(|said| said.holds(state)),
            Said::Never => false,
        }
    }
}

fn value(random: &mut Random, option: Option<&'static [(&'static str, i32)]>) -> (String, i32) {
    let Some(named) = option else {
        let value = random.below(9) as i32 - 3;
        return (value.to_string(), value);
    };
    let (name, value) = random.one(named);
    let bare = name != "is" && !name.contains(' ');
    let said = match random.below(if bare { 4 } else { 3 }) {
        0 => value.to_string(),
        1 => format!("'{name}'"),
        2 => format!("\"{name}\""),
        _ => name.to_string(),
    };
    (said, value)
}

fn term(random: &mut Random) -> (String, Said) {
    let at = random.below(OPTIONS.len() + FREE.len());
    let (name, option) = OPTIONS.get(at).map_or_else(|| (FREE[at - OPTIONS.len()], None), |(name, named)| (*name, Some(*named)));
    let variable = if random.below(3) == 0 { name.to_ascii_uppercase() } else { name.to_string() };
    let one = |how: &'static str, value: i32| Said::Term(name.to_string(), how, vec![value]);
    if random.below(5) == 0 {
        if let Some((_, on)) = option.filter(|named| named.len() == 2).and_then(|named| named.iter().find(|(name, _)| *name == "on")) {
            return (variable, one("is", *on));
        }
    }
    match random.below(8) {
        0 | 1 => {
            let each: Vec<(String, i32)> = (0..random.below(3) + 1).map(|_| value(random, option)).collect();
            let words = each.iter().map(|(said, _)| said.as_str()).collect::<Vec<_>>().join(random.one(&[", ", ",", " , "]));
            let held = Said::Term(name.to_string(), "in", each.iter().map(|(_, value)| *value).collect());
            match random.below(2) {
                0 => (format!("{variable} in [{words}]"), held),
                _ => (format!("{variable} not in [{words}]"), Said::Not(Box::new(held))),
            }
        }
        2 | 3 => {
            let (said, value) = value(random, option);
            let how = random.one(&["<", "<=", ">", ">="]);
            (format!("{variable}{space}{how}{space}{said}", space = random.one(&["", " "])), one(how, value))
        }
        4 | 5 => {
            let (said, value) = value(random, option);
            (format!("{variable} {} {said}", random.one(&["is", "=="])), one("is", value))
        }
        _ => {
            let (said, value) = value(random, option);
            (format!("{variable} {} {said}", random.one(&["is not", "!="])), Said::Not(Box::new(one("is", value))))
        }
    }
}

fn condition(random: &mut Random, deep: usize) -> (String, Said) {
    let within = |(text, said): (String, Said)| if matches!(said, Said::All(_) | Said::Any(_)) { (format!("({text})"), said) } else { (text, said) };
    match random.below(if deep == 0 { 3 } else { 9 }) {
        0..=2 => match random.below(20) {
            0 => (String::from("never"), Said::Never),
            _ => term(random),
        },
        3 => {
            let (text, said) = condition(random, deep - 1);
            (format!("not ({text})"), Said::Not(Box::new(said)))
        }
        4 => {
            let (text, said) = term(random);
            (format!("not {text}"), Said::Not(Box::new(said)))
        }
        5 | 6 => {
            let (texts, each): (Vec<String>, Vec<Said>) = (0..random.below(3) + 2).map(|_| within(condition(random, deep - 1))).unzip();
            (texts.join(" and "), Said::All(each))
        }
        _ => {
            let (texts, each): (Vec<String>, Vec<Said>) = (0..random.below(3) + 2).map(|_| condition(random, deep - 1)).unzip();
            (texts.join(" or "), Said::Any(each))
        }
    }
}

fn choices() -> Choices {
    let mut out = Choices::default();
    for (variable, named) in OPTIONS {
        out.insert(variable, named.iter().map(|(name, value)| (name.to_string(), *value)).collect());
    }
    out.alias("cap", "hat");
    out
}

fn states() -> Vec<BTreeMap<String, i32>> {
    let stepped = OPTIONS.iter().map(|(name, named)| (name.to_ascii_lowercase(), named.iter().map(|(_, value)| *value).collect::<Vec<i32>>()));
    let free = FREE.iter().map(|name| (name.to_string(), vec![-9, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 9]));
    stepped.chain(free).fold(vec![BTreeMap::new()], |states, (name, values)| {
        states.iter().flat_map(|state| values.iter().map(|value| { let mut state = state.clone(); state.insert(name.clone(), *value); state }).collect::<Vec<_>>()).collect()
    })
}

#[test]
fn a_condition_holds_where_it_says_and_is_spelled_to_read_back_as_itself() {
    let (choices, named, states) = (choices(), Named::new(), states());
    for seed in 1..=2_000u64 {
        let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let (text, said) = condition(&mut random, 3);
        let when = read(&text, &choices, &named).unwrap_or_else(|fault| panic!("{seed}: `{text}` is refused: {fault}"));
        for state in (0..40).map(|_| &states[random.below(states.len())]) {
            assert_eq!(when.holds(state), said.holds(state), "{seed}: `{text}` at {state:?}");
        }
        let Some(spelled) = spell(&when, &choices) else {
            assert!(choices.space().always(when.meaning()), "{seed}: `{text}` is said to hold everywhere");
            continue;
        };
        let back = read(&spelled, &choices, &named).unwrap_or_else(|fault| panic!("{seed}: `{text}` is spelled `{spelled}`: {fault}"));
        assert!(choices.space().same(back.meaning(), when.meaning()), "{seed}: `{text}` is spelled `{spelled}`");
        assert_eq!(spell(&back, &choices).as_deref(), Some(spelled.as_str()), "{seed}: `{text}`");
        let there = renamed(&text, &mut |name| Some(format!("{name}_")));
        let again = there.and_then(|text| renamed(&text, &mut |name| name.strip_suffix('_').map(str::to_string)));
        assert_eq!(again.as_deref().unwrap_or("never"), if again.is_some() { &text } else { "never" }, "{seed}");
    }
}

#[test]
fn any_text_reads_or_is_refused_at_a_place_inside_it() {
    const WORDS: [&str; 26] = ["Hair", "hat", "cap", "tone", "is", "not", "in", "and", "or", "never", "(", ")", "[", "]", ",", "==", "=", "!", "<", "'", "\"", "é", "Figure", "Draw", "has", "3"];
    let (choices, named) = (choices(), Named::new());
    for seed in 1..=20_000u64 {
        let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let text: String = (0..random.below(12)).map(|_| format!("{}{}", random.one(&WORDS), random.one(&["", " "]))).collect();
        if let Err(fault) = read(&text, &choices, &named) {
            assert!(fault.at.start <= fault.at.end && text.get(fault.at.clone()).is_some(), "{seed}: `{text}` is refused at {:?}", fault.at);
        }
    }
}
