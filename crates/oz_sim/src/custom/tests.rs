//! The option table, saved variants, and the pads' own arithmetic.

use super::*;

#[test]
fn the_table_is_in_order_and_whole() {
    for (i, def) in OPTIONS.iter().enumerate() {
        assert_eq!(def.opt as usize, i, "{} is out of place", def.id);
        assert!((def.default as usize) < def.values.len(), "{}", def.id);
        assert!(def.values.len() >= 2 && !def.help.is_empty());
        assert_eq!(OPTIONS.iter().filter(|o| o.id == def.id).count(), 1);
        for (label, _) in def.values {
            assert_eq!(def.values.iter().filter(|(l, _)| l == label).count(), 1, "{} {label}", def.id);
        }
    }
    for game in Game::ALL {
        let v = Variant::of(game);
        for tab in [Tab::Match, Tab::Players, Tab::Weapons] {
            assert!(OPTIONS.iter().any(|o| o.tab == tab && o.shown(&v)), "{game:?} has an empty {tab:?} page");
        }
    }
}

#[test]
fn presets_have_their_own_names_and_survive_a_file() {
    let all = presets();
    assert!(all.len() > 20);
    for v in &all {
        assert_eq!(all.iter().filter(|o| o.name == v.name).count(), 1, "{}", v.name);
        assert!(v.name.len() <= NAME_MAX, "{}", v.name);
        assert_eq!(Variant::from_text(&v.to_text()).as_ref(), Some(v), "{}", v.name);
    }
}

#[test]
fn damaged_files_do_no_harm() {
    assert!(Variant::from_text("").is_none());
    assert!(Variant::from_text("game = chess").is_none());
    let v = Variant::from_text("game = hill\nscore = A MILLION\nnonsense\nspeed = 200%\nfuture = 3").unwrap();
    assert_eq!((v.game, v.label(Opt::Speed), v.is_default(Opt::Score)), (Game::Hill, "200%", true));
    let odd = Variant { name: String::new(), game: Game::Race, set: vec![250; 3] }.sane();
    assert_eq!(odd.set.len(), OPTIONS.len());
    for def in OPTIONS {
        let _ = (odd.label(def.opt), odd.value(def.opt));
    }
}
