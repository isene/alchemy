//! The experiments. Each one names a thing to make happen and says
//! enough to get you started. The check looks at the bench, so there is
//! only one way to pass: do it.

use crate::chem::{species, Glass, Vessel, PER_ML};

pub struct Lesson {
    pub title: &'static str,
    pub goal: &'static str,
    pub hint: &'static str,
    /// True once a vessel on the bench shows what the goal asked for.
    pub done: fn(&Vessel) -> bool,
    /// The glass and the steps that pass it, the way the hint says. The
    /// test runs them, and `--png` shows the bench where they end.
    pub glass: Glass,
    pub steps: &'static [Step],
}

/// One thing done at the bench.
pub enum Step {
    /// Millilitres of water.
    Water(f64),
    /// Millimoles of a substance.
    Pour(&'static str, f64),
    /// Seconds of letting it run.
    Wait(f64),
    /// Light the burner.
    Burner,
    /// Dip the wire and hold it in the flame.
    Flame,
}

use Step::{Burner, Flame, Pour, Wait, Water};

pub static LESSONS: &[Lesson] = &[
    Lesson {
        title: "The blue",
        goal: "Make a blue solution.",
        hint: "Water, then copper sulfate. This is the blue in every chemistry set, \
               and the first thing most chemists ever made.",
        done: |v| v.amount("CuSO4") > 1.0 && v.volume() > 1.0,
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("CuSO4", 10.0)],
    },
    Lesson {
        title: "Iodine on starch",
        goal: "Turn a glass of starch water blue black.",
        hint: "Water, starch, then a flake of iodine. The iodine slips inside the \
               starch and the colour is so strong that a trace shows up.",
        done: |v| v.blue() > 0.5,
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("starch", 2.0), Pour("I2", 5.0)],
    },
    Lesson {
        title: "Make table salt",
        goal: "Make salt from an acid and a base, then boil the water off to see it.",
        hint: "Hydrochloric acid and caustic soda in the same glass, in equal measures. \
               Both are nasty; what they leave is on your dinner. Then light the burner \
               and wait for the water to go.",
        done: |v| v.amount("NaCl") > 5.0 && v.volume() < 0.5,
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("HCl", 10.0), Pour("NaOH", 10.0), Wait(5.0), Burner, Wait(60.0)],
    },
    Lesson {
        title: "Find the chloride",
        goal: "Show that a solution holds a chloride.",
        hint: "Silver nitrate on salt water. A white curd means chloride. Try it on \
               potassium iodide too and watch the colour change.",
        done: |v| v.amount("AgCl") > 1.0,
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("NaCl", 10.0), Pour("AgNO3", 10.0), Wait(3.0)],
    },
    Lesson {
        title: "Golden rain",
        goal: "Make bright yellow flakes fall through the water.",
        hint: "Lead nitrate and potassium iodide. Both solutions are clear, and what \
               falls out of them is not.",
        done: |v| v.amount("PbI2") > 1.0,
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("PbNO3", 10.0), Pour("KI", 20.0), Wait(3.0)],
    },
    Lesson {
        title: "Chalk out of thin air",
        goal: "Turn limewater milky with a gas you made yourself.",
        hint: "Put limewater in the glass, then baking soda (sodium bicarbonate) and an \
               acid. The fizz is carbon dioxide, and the cloud it leaves is chalk.",
        done: |v| v.seen.contains("CO2") && v.amount("CaCO3") > 0.5,
        glass: Glass::Beaker,
        steps: &[Water(60.0), Pour("CaOH2", 5.0), Pour("NaHCO3", 10.0), Pour("HCl", 10.0), Wait(30.0)],
    },
    Lesson {
        title: "A silver tree",
        goal: "Grow silver on a strip of copper.",
        hint: "Copper in silver nitrate, in a beaker so you can see it. The copper \
               takes the nitrate and hands over its electrons; the silver has nowhere \
               to go but out. It takes a minute.",
        done: |v| v.amount("Ag") > 3.0,
        glass: Glass::Beaker,
        steps: &[Water(50.0), Pour("AgNO3", 20.0), Pour("Cu", 8.0), Wait(120.0)],
    },
    Lesson {
        title: "The iodine clock",
        goal: "Mix a glass that sits clear for a while and then snaps blue.",
        hint: "In a beaker: water, hydrogen peroxide, potassium iodide, sulfuric acid, \
               starch, and one measure of hypo. The hypo eats the iodine as fast as it \
               is made. When the hypo runs out, the starch gets it all at once.",
        done: |v| v.blue() > 0.5 && v.seen.contains("Na2S2O3") && v.seen.contains("H2O2"),
        glass: Glass::Beaker,
        steps: &[Water(100.0), Pour("H2O2", 40.0), Pour("KI", 20.0), Pour("H2SO4", 10.0), Pour("starch", 5.0), Pour("Na2S2O3", 4.0), Wait(120.0)],
    },
    Lesson {
        title: "The clock that keeps going",
        goal: "Make one that swings blue and clear and blue again, four times over.",
        hint: "In a beaker: water, potassium iodate, hydrogen peroxide (plenty), malonic \
               acid, manganese sulfate, sulfuric acid and starch. Iodous acid makes more \
               of itself, and that is what makes it swing instead of settle.",
        done: |v| v.flips >= 4,
        glass: Glass::Beaker,
        steps: &[Water(100.0), Pour("KIO3", 60.0), Pour("H2O2", 400.0), Pour("MA", 200.0), Pour("MnSO4", 2.0), Pour("H2SO4", 20.0), Pour("starch", 5.0), Wait(200.0)],
    },
    Lesson {
        title: "Flame colours",
        goal: "Find the salt that burns blue green.",
        hint: "Dissolve a salt, then dip the wire for a flame test: the t key. Every \
               metal has its own colour, which is how we know what the stars are made of.",
        done: |v| { let f = v.flame(); matches!(f, Some(((_, g, b), _)) if g > 150 && b > 120) },
        glass: Glass::Tube,
        steps: &[Water(10.0), Pour("CuSO4", 10.0), Flame],
    },
];

impl Lesson {
    /// A glass taken through the steps: the bench at the end of the
    /// experiment.
    pub fn staged(&self) -> Vessel {
        let mut v = Vessel::new(self.glass);
        for step in self.steps {
            match *step {
                Water(ml) => v.add("H2O", ml * PER_ML),
                Pour(key, mmol) => v.add(key, mmol),
                Wait(s) => for _ in 0..(s / 0.05) as usize { v.step(0.05); },
                Burner => v.burner = true,
                Flame => {}
            }
        }
        v
    }

    /// True when the experiment ends with a flame test.
    pub fn flames(&self) -> bool {
        self.steps.iter().any(|s| matches!(s, Flame))
    }

    /// The names and keys of what goes in, for the search.
    fn reagents(&self) -> String {
        let names = self.steps.iter().filter_map(|s| match *s {
            Pour(key, _) => species(key).map(|sp| format!("{} {key}", sp.name)),
            _ => None,
        });
        names.collect::<Vec<_>>().join(" ").to_lowercase()
    }
}

/// The experiment a search means, counted from 1: a title that is the
/// text, starts with it or holds it, then one whose reagents hold every
/// word, then one whose goal and hint do. Case does not matter.
pub fn find(query: &str) -> Option<usize> {
    let q = query.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() { return None; }
    let titles: Vec<String> = LESSONS.iter().map(|l| l.title.to_lowercase()).collect();
    let all_in = |text: String| words.iter().all(|w| text.contains(w));
    titles.iter().position(|t| *t == q)
        .or_else(|| titles.iter().position(|t| t.starts_with(&q)))
        .or_else(|| titles.iter().position(|t| t.contains(&q)))
        .or_else(|| LESSONS.iter().position(|l| all_in(l.reagents())))
        .or_else(|| LESSONS.iter().position(|l| all_in(format!("{} {}", l.goal, l.hint).to_lowercase())))
        .map(|i| i + 1)
}

/// Which experiments have been passed, kept in `~/.alchemy/done`.
pub fn load_done(path: &std::path::Path) -> Vec<bool> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    (0..=LESSONS.len()).map(|i| text.split_whitespace().any(|d| d == i.to_string())).collect()
}

pub fn save_done(path: &std::path::Path, done: &[bool]) {
    let list: Vec<String> = done.iter().enumerate().filter(|(_, &d)| d).map(|(i, _)| i.to_string()).collect();
    let _ = std::fs::write(path, list.join(" "));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chem::{Glass, Vessel};

    #[test]
    fn every_experiment_can_be_passed() {
        // Each one done the way its steps say, which is how the hint says.
        for (n, lesson) in LESSONS.iter().enumerate() {
            assert!((lesson.done)(&lesson.staged()), "experiment {} ({}) cannot be passed", n + 1, lesson.title);
        }
    }

    #[test]
    fn a_search_finds_the_experiment() {
        assert_eq!(find("The iodine clock"), Some(8));
        assert_eq!(find("iodine clock"), Some(8));
        assert_eq!(find("clock"), Some(8));
        assert_eq!(find("flame test"), Some(10));
        assert_eq!(find("silver chloride"), Some(4));
        assert_eq!(find("lead iodide"), Some(5));
        assert_eq!(find("carbonate"), Some(6));
        assert_eq!(find("potassium iodide"), Some(5));
        assert_eq!(find("no such thing"), None);
        assert_eq!(find("  "), None);
    }

    #[test]
    fn an_empty_bench_passes_nothing() {
        let v = Vessel::new(Glass::Tube);
        for lesson in LESSONS { assert!(!(lesson.done)(&v), "{} passes on an empty glass", lesson.title); }
    }
}
