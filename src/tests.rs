use crate::{Error, Jargon, Key};

fn remaining(j: Jargon) -> Vec<String> {
    j.0.into_iter().flatten().collect()
}

#[test]
fn short_key() {
    let key: Key = "-a".into();

    assert_eq!(
        key,
        Key::Short {
            char: '-',
            txt: 'a'
        }
    )
}

#[test]
fn long_key() {
    let key: Key = "--all".into();

    assert_eq!(
        key,
        Key::Long {
            char: '-',
            txt: "all".to_string()
        }
    )
}

#[test]
fn sub_key() {
    let key: Key = "beans".into();

    assert_eq!(
        key,
        Key::Sub {
            txt: "beans".into(),
        }
    )
}

#[test]
fn dual_key_be() {
    let dk: Key = ["-a", "--all"].into();

    assert_eq!(
        dk,
        Key::Dual {
            char: '-',
            s_txt: 'a',
            l_txt: "all".to_string(),
        }
    )
}

#[test]
fn dual_key_le() {
    let dk: Key = ["--all", "-a"].into();

    assert_eq!(
        dk,
        Key::Dual {
            char: '-',
            s_txt: 'a',
            l_txt: "all".to_string(),
        }
    )
}

#[test]
#[should_panic]
fn dual_key_with_sub() {
    let _: Key = ["-all", "beans"].into();
}

#[test]
fn fmt_short_key() {
    let key: Key = "-a".into();
    assert_eq!(format!("{}", key), "-a".to_string(),)
}

#[test]
fn fmt_long_key() {
    let key: Key = "--all".into();
    assert_eq!(format!("{}", key), "--all".to_string(),)
}

#[test]
fn fmt_dual_key() {
    let key: Key = ["-a", "--all"].into();
    assert_eq!(format!("{}", key), "-a, --all".to_string(),)
}

#[test]
fn fmt_sub_key() {
    let key: Key = "beans".into();
    assert_eq!(format!("{}", key), "beans".to_string())
}

#[test]
fn jargon() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert_eq!(
        remaining(j),
        vec![
            "jargon".to_string(),
            "-a".to_string(),
            "-b".to_string(),
            "beans".to_string(),
        ]
    )
}

#[test]
fn jargon_finish() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "b".to_string(),
        "beans".to_string(),
    ]);

    j.contains("-a");

    assert_eq!(
        j.finish().unwrap(),
        vec!["b".to_string(), "beans".to_string(),]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_short_t() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains_nomut("-a"));

    assert_eq!(
        remaining(j),
        vec![
            "jargon".to_string(),
            "-a".to_string(),
            "-b".to_string(),
            "beans".to_string(),
        ]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_short_f() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains_nomut("-a"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_short_t_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains("-a"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_short_f_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains("-a"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_long_t() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "--all".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains_nomut("--all"));

    assert_eq!(
        remaining(j),
        vec![
            "jargon".to_string(),
            "--all".to_string(),
            "-b".to_string(),
            "beans".to_string(),
        ]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_long_f() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains_nomut("--all"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_long_t_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "--all".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains("--all"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_long_f_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains("--all"));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_dual_s_t() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains_nomut(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec![
            "jargon".to_string(),
            "-a".to_string(),
            "-b".to_string(),
            "beans".to_string(),
        ]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_dual_s_f() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains_nomut(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_dual_s_t_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-a".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_dual_l_f_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_dual_l_t() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "--all".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains_nomut(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec![
            "jargon".to_string(),
            "--all".to_string(),
            "-b".to_string(),
            "beans".to_string(),
        ]
    )
}

#[test]
#[cfg(feature = "no_mut")]
fn jargon_contains_dual_l_f() {
    let j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(!j.contains_nomut(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_contains_dual_l_t_rmv() {
    let mut j = Jargon::from_vec(vec![
        "jargon".to_string(),
        "--all".to_string(),
        "-b".to_string(),
        "beans".to_string(),
    ]);

    assert!(j.contains(["-a", "--all"]));

    assert_eq!(
        remaining(j),
        vec!["jargon".to_string(), "-b".to_string(), "beans".to_string(),]
    )
}

#[test]
fn jargon_arg_option_short_t() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg("-a").unwrap(), Some("hello".to_string()),)
}

#[test]
fn jargon_arg_option_short_fa() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
        "--hello".to_string(),
        "world".to_string(),
    ]);

    assert!(j.option_arg::<String, &str>("-a").is_err())
}

#[test]
fn jargon_arg_option_short_fm() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
    ]);

    assert!(j.option_arg::<String, &str>("-a").is_err())
}

#[test]
fn jargon_arg_option_short_f() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg::<String, &str>("-a"), Ok(None),)
}

#[test]
fn jargon_arg_option_long_t() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg("--all").unwrap(), Some("hello".to_string()),)
}

#[test]
fn jargon_arg_option_long_fa() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
        "--hello".to_string(),
        "world".to_string(),
    ]);

    assert!(j.option_arg::<String, &str>("--all").is_err())
}

#[test]
fn jargon_arg_option_long_fm() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
    ]);

    assert!(j.option_arg::<String, &str>("--all").is_err())
}

#[test]
fn jargon_arg_option_long_f() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg::<String, &str>("--all"), Ok(None),)
}

#[test]
fn jargon_arg_option_dual_s_t() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(
        j.option_arg(["-a", "--all"]).unwrap(),
        Some("hello".to_string()),
    )
}

#[test]
fn jargon_arg_option_dual_s_fa() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
        "--hello".to_string(),
        "world".to_string(),
    ]);

    assert!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]).is_err())
}

#[test]
fn jargon_arg_option_dual_s_fm() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "-a".to_string(),
    ]);

    assert!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]).is_err())
}

#[test]
fn jargon_arg_option_dual_s_f() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]), Ok(None),)
}

#[test]
fn jargon_arg_option_dual_l_t() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(
        j.option_arg::<String, [&str; 2]>(["-a", "--all"]).unwrap(),
        Some("hello".to_string()),
    )
}

#[test]
fn jargon_arg_option_dual_l_fa() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
        "--hello".to_string(),
        "world".to_string(),
    ]);

    assert!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]).is_err())
}

#[test]
fn jargon_arg_option_dual_l_fm() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "--all".to_string(),
    ]);

    assert!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]).is_err())
}

#[test]
fn jargon_arg_option_dual_l_f() {
    let mut j = Jargon::from_vec(vec![
        "jargon_arg_option_short_t".to_string(),
        "hello".to_string(),
        "world".to_string(),
    ]);

    assert_eq!(j.option_arg::<String, [&str; 2]>(["-a", "--all"]), Ok(None),)
}

#[test]
fn key_short_is_short() {
    let k: Key = "-a".into();
    assert!(k.is_short())
}

#[test]
fn key_short_is_long() {
    let k: Key = "-a".into();
    assert!(!k.is_long())
}

#[test]
fn key_short_is_dual() {
    let k: Key = "-a".into();
    assert!(!k.is_dual())
}

#[test]
fn key_short_is_sub() {
    let k: Key = "-a".into();
    assert!(!k.is_sub())
}

#[test]
fn key_long_is_short() {
    let k: Key = "--all".into();
    assert!(!k.is_short())
}

#[test]
fn key_long_is_long() {
    let k: Key = "--all".into();
    assert!(k.is_long())
}

#[test]
fn key_long_is_dual() {
    let k: Key = "--all".into();
    assert!(!k.is_dual())
}

#[test]
fn key_long_is_sub() {
    let k: Key = "--all".into();
    assert!(!k.is_sub())
}

#[test]
fn key_dual_is_short() {
    let k: Key = ["-a", "--all"].into();
    assert!(!k.is_short())
}

#[test]
fn key_dual_is_long() {
    let k: Key = ["-a", "--all"].into();
    assert!(!k.is_long())
}

#[test]
fn key_dual_is_dual() {
    let k: Key = ["-a", "--all"].into();
    assert!(k.is_dual())
}

#[test]
fn key_dual_is_sub() {
    let k: Key = ["-a", "--all"].into();
    assert!(!k.is_sub())
}

#[test]
fn key_sub_is_short() {
    let k: Key = "subcmd".into();
    assert!(!k.is_short())
}

#[test]
fn key_sub_is_long() {
    let k: Key = "subcmd".into();
    assert!(!k.is_long())
}

#[test]
fn key_sub_is_dual() {
    let k: Key = "subcmd".into();
    assert!(!k.is_dual())
}

#[test]
fn key_sub_is_sub() {
    let k: Key = "subcmd".into();
    assert!(k.is_sub())
}

#[test]
fn key_short_char() {
    let k: Key = "-a".into();
    assert_eq!(k.char(), '-',)
}

#[test]
fn key_long_char() {
    let k: Key = "--all".into();
    assert_eq!(k.char(), '-')
}

#[test]
fn key_dual_char() {
    let k: Key = ["-a", "--all"].into();
    assert_eq!(k.char(), '-')
}

#[test]
fn key_sub_char() {
    let k: Key = "beans".into();
    assert_eq!(k.char(), '\0',)
}

#[test]
fn key_short_text() {
    let k: Key = "-a".into();
    assert_eq!(k.text(), "a".to_string(),)
}

#[test]
fn key_long_text() {
    let k: Key = "--all".into();
    assert_eq!(k.text(), "all".to_string(),)
}

#[test]
fn key_dual_text() {
    let k: Key = ["-a", "--all"].into();
    assert_eq!(k.text(), "all",)
}

#[test]
fn key_sub_text() {
    let k: Key = "beans".into();
    assert_eq!(k.text(), "beans",)
}

#[test]
fn from_env() {
    let j = Jargon::from_env().unwrap();
    assert!(!j.0.is_empty());
}

#[test]
fn on_sub_v_e() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "subsub".to_string()]);

    fn subsub(v: Vec<String>) {
        assert_eq!(v, vec!["subsub".to_string(),])
    }

    j.on_subcommand("subsub", subsub);
}

#[test]
fn on_sub_v_w() {
    let mut j = Jargon::from_vec(vec![
        "on_sub".to_string(),
        "subsub".to_string(),
        "test".to_string(),
    ]);

    fn subsub(v: Vec<String>) {
        assert_eq!(v, vec!["subsub".to_string(), "test".to_string(),])
    }

    j.on_subcommand("subsub", subsub);
}

#[test]
fn on_sub_none() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "test".to_string()]);

    fn subsub(_: Vec<String>) {
        panic!()
    }

    j.on_subcommand("subsub", subsub);
}

#[test]
fn on_sub_opt_e() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "subsub".to_string()]);

    fn subsub(_: Vec<String>) -> Option<u8> {
        Some(1u8)
    }

    assert_eq!(j.opt_on_subcommand("subsub", subsub), Some(1u8),)
}

#[test]
fn on_sub_opt_w() {
    let mut j = Jargon::from_vec(vec![
        "on_sub".to_string(),
        "subsub".to_string(),
        "test".to_string(),
    ]);

    fn subsub(v: Vec<String>) -> Option<u8> {
        assert_eq!(v, vec!["subsub".to_string(), "test".to_string(),]);

        Some(1u8)
    }

    assert_eq!(j.opt_on_subcommand("subsub", subsub), Some(1u8),)
}

#[test]
fn on_sub_opt_none() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "test".to_string()]);

    fn subsub(_: Vec<String>) -> Option<u8> {
        panic!()
    }

    assert_eq!(j.opt_on_subcommand("subsub", subsub), None,)
}

#[test]
fn on_sub_res_e() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "subsub".to_string()]);

    fn subsub(_: Vec<String>) -> Result<(), Error> {
        Ok(())
    }

    assert_eq!(j.res_on_subcommand("subsub", subsub), Ok(()))
}

#[test]
fn on_sub_res_none() {
    let mut j = Jargon::from_vec(vec!["on_sub".to_string(), "test".to_string()]);

    fn subsub(_: Vec<String>) -> Result<(), Error> {
        panic!()
    }

    assert_eq!(
        j.res_on_subcommand("subsub", subsub),
        Err(Error::MissingArg("subsub".into())),
    )
}

#[test]
fn on_sub_res_w() {
    let mut j = Jargon::from_vec(vec![
        "on_sub".to_string(),
        "subsub".to_string(),
        "test".to_string(),
    ]);

    fn subsub(_: Vec<String>) -> Result<(), Error> {
        Ok(())
    }

    assert_eq!(j.res_on_subcommand("subsub", subsub), Ok(()))
}

#[test]
fn sub_mut_s_e() {
    let mut j: Jargon = Jargon::from_vec(vec!["sub_mut_s".to_string(), "subsub".to_string()]);

    if let Some(v) = j.subcommand("subsub") {
        assert_eq!(v, vec!["subsub".to_string(),])
    }
}

#[test]
fn sub_mut_s_w() {
    let mut j: Jargon = Jargon::from_vec(vec![
        "sub_mut_s".to_string(),
        "subsub".to_string(),
        "test".to_string(),
    ]);

    if let Some(v) = j.subcommand("subsub") {
        assert_eq!(v, vec!["subsub".to_string(), "test".to_string(),])
    }
}

#[test]
fn sub_mut_none() {
    let mut j: Jargon = Jargon::from_vec(vec!["sub_mut_none".to_string(), "test".to_string()]);

    assert_eq!(j.subcommand("subsub"), None,)
}

#[test]
#[cfg(feature = "no_mut")]
fn sub_s_e() {
    let j: Jargon = Jargon::from_vec(vec!["sub_mut_s".to_string(), "subsub".to_string()]);

    if let Some(v) = j.subcommand_nomut("subsub") {
        assert_eq!(v, vec!["subsub".to_string(),])
    }
}

#[test]
fn sub_s_w() {
    let mut j: Jargon = Jargon::from_vec(vec![
        "sub_mut_s".to_string(),
        "subsub".to_string(),
        "test".to_string(),
    ]);

    if let Some(v) = j.subcommand("subsub") {
        assert_eq!(v, vec!["subsub".to_string(), "test".to_string(),])
    }
}

#[test]
fn sub_none() {
    let mut j: Jargon = Jargon::from_vec(vec!["sub_mut_none".to_string(), "test".to_string()]);

    assert_eq!(j.subcommand("subsub"), None,)
}

#[test]
fn fmt_error_missing() {
    assert_eq!(
        Error::MissingArg("--all".into()).to_string(),
        "Missing argument: '--all'".to_string(),
    )
}

#[test]
fn fmt_error_other() {
    let e = Error::Other(std::io::Error::new(std::io::ErrorKind::AddrInUse, "test").to_string());
    assert_eq!(e.to_string(), "test".to_string(),)
}

#[test]
fn empty_path() {
    let mut j = Jargon::from_vec(vec!["ox", ""]);
    assert!(!j.contains("-h"));
    assert_eq!(j.opt_next::<String>(), None);
}

#[test]
fn empty_value() {
    let mut j = Jargon::from_vec(vec!["ox", "-f", "", "a.rs"]);
    assert!(!j.contains("-h"));
    assert_eq!(
        j.result_arg::<String, _>("-f"),
        Err(Error::MissingArg("-f".into()))
    );
    assert_eq!(j, Jargon::from_vec(vec!["ox", "-f", "", "a.rs"]));
}

#[test]
fn unicode_paths() {
    let mut j = Jargon::from_vec(vec!["ox", "©", "中文.rs", "😀.txt"]);
    assert!(!j.contains(["-h", "--help"]));
    assert_eq!(j.finish().unwrap(), ["©", "中文.rs", "😀.txt"]);
}

#[test]
fn program_name_is_never_an_argument() {
    let mut j = Jargon::from_vec(vec!["run", "1", "2"]);
    assert!(!j.contains("run"));
    assert_eq!(j.subcommand("run"), None);
    assert_eq!(j.option_arg::<u8, _>("run"), Ok(None));
    assert_eq!(j.opt_next::<u8>(), Some(1));
    assert_eq!(j.finish().unwrap(), ["2"]);
    assert!(
        Jargon::from_vec(Vec::<String>::new())
            .finish()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn failed_conversions_preserve_input() {
    let mut j = Jargon::from_vec(vec!["app", "-n", "oops", "next"]);
    assert!(j.option_arg::<u8, _>("-n").is_err());
    assert_eq!(
        j.option_arg::<String, _>("-n").unwrap().as_deref(),
        Some("oops")
    );
    assert_eq!(j.opt_next::<u8>(), None);
    assert_eq!(j.finish().unwrap(), ["next"]);
}

#[test]
fn checked_positionals() {
    assert!(Jargon::from_vec(vec!["ox", ""]).finish().is_err());
    assert_eq!(Jargon::from_vec(vec!["ox", " "]).finish().unwrap(), [" "]);
}

#[test]
fn unicode_keys_and_custom_prefixes() {
    for s in ["", "©", "😀", "-", "."] {
        assert_eq!(Key::from(s).text(), s);
        assert_eq!(Key::from(s.to_owned()), Key::from(s));
    }
    let mut j = Jargon::from_vec(vec!["app", "-é", "©字", "++verbose", "-"]);
    assert!(j.contains(["-é", "--éditer"]));
    assert!(j.contains(["©字", "©©文字"]));
    assert!(j.contains(["+v", "++verbose"]));
    assert_eq!(j.finish().unwrap(), ["-"]);
}

#[test]
fn subcommand_starts_at_match() {
    let mut j = Jargon::from_vec(vec!["app", "-v", "run", "file"]);
    assert_eq!(j.subcommand("run").unwrap(), ["run", "file"]);
    assert!(j.contains("-v"));
    assert_eq!(j.finish().unwrap(), ["run", "file"]);
}

#[test]
fn separator_protects_all_following_arguments() {
    let mut j = Jargon::from_vec(vec!["ox", "a.rs", "--", "-h", "-v", "--", "-f", "run"]);
    assert!(!j.contains(["-h", "--help"]));
    assert!(!j.contains("-v"));
    assert!(!j.contains("--"));
    assert_eq!(j.option_arg::<String, _>("-f"), Ok(None));
    assert_eq!(j.subcommand("run"), None);
    #[cfg(feature = "no_mut")]
    assert!(!j.contains_nomut("-h"));
    assert_eq!(j.finish().unwrap(), ["a.rs", "-h", "-v", "--", "-f", "run"]);
}

#[test]
fn literal_separator_and_explicit_paths() {
    let mut j = Jargon::from_vec(vec!["ox", "-v", "./-h", "-", "--", "--"]);
    assert!(j.contains("-v"));
    assert_eq!(j.finish().unwrap(), ["./-h", "-", "--"]);
    assert_eq!(
        Jargon::from_vec(vec!["ox", "--", "--"]).finish().unwrap(),
        ["--"]
    );
}

#[test]
fn unknown_options_are_not_paths() {
    for arg in ["--bad", "--filetype=Lua", "-x"] {
        let mut j = Jargon::from_vec(vec!["ox", arg, "a.rs"]);
        assert_eq!(j.option_arg::<String, _>(["-f", "--filetype"]), Ok(None));
        assert!(j.finish().unwrap_err().to_string().contains(arg));
    }
}

#[test]
fn incomplete_option_cannot_become_a_path() {
    let mut j = Jargon::from_vec(vec!["ox", "-f"]);
    assert!(j.option_arg::<String, _>("-f").is_err());
    assert!(j.finish().is_err());
}
#[test]
fn options_distinguish_missing_invalid_and_absent() {
    for args in [
        vec!["ox", "-f"],
        vec!["ox", "-f", ""],
        vec!["ox", "-f", "--", "file"],
        vec!["ox", "-f", "-v"],
    ] {
        let mut j = Jargon::from_vec(args);
        let original = j.clone();
        let err = j.option_arg::<String, _>(["-f", "--filetype"]).unwrap_err();
        assert_eq!(err.to_string(), "Missing value for '-f'");
        assert_eq!(j, original);
    }
    let mut j = Jargon::from_vec(vec!["ox", "--filetype", "Lua", "--", "-f"]);
    assert!(j.option_arg::<u8, _>("--filetype").is_err());
    assert_eq!(
        j.option_arg::<String, _>("--filetype").unwrap().as_deref(),
        Some("Lua")
    );
    assert_eq!(j.option_arg::<String, _>("-f"), Ok(None));
    assert_eq!(j.finish().unwrap(), ["-f"]);
}

#[test]
fn next_keeps_the_separator_in_effect() {
    let mut j = Jargon::from_vec(vec!["ox", "+f", "--", "--", "-h"]);
    assert!(j.option_arg::<String, _>("+f").is_err());
    assert!(j.contains("+f"));
    assert_eq!(j.opt_next::<String>().as_deref(), Some("--"));
    assert!(!j.contains("-h"));
    assert_eq!(j.finish().unwrap(), ["-h"]);
    assert!(Jargon::from_vec(vec!["ox", "--", ""]).finish().is_err());
}

#[test]
fn removed_arguments_never_join_an_option_to_a_file() {
    let mut j = Jargon::from_vec(vec!["ox", "-f", "-r", "a.rs"]);
    assert!(j.contains("-r"));
    let err = j.option_arg::<String, _>("-f").unwrap_err();
    assert_eq!(err.to_string(), "Missing value for '-f'");
    assert!(j.result_arg::<String, _>("-f").is_err());
    assert!(j.contains("-f"));
    assert_eq!(j.finish().unwrap(), ["a.rs"]);

    let mut j = Jargon::from_vec(vec!["ox", "-f", "-c", "x.lua", "a.rs"]);
    assert_eq!(j.result_arg::<String, _>("-c").unwrap(), "x.lua");
    assert!(j.option_arg::<String, _>("-f").is_err());
}

#[test]
fn repeated_flags_are_idempotent() {
    let key = ["-r", "--readonly"];
    let mut j = Jargon::from_vec(vec!["ox", "-r", "a.rs", "--readonly", "-r", "--", "-r"]);
    assert!(j.contains(key));
    assert!(!j.contains(key));
    assert_eq!(j.finish().unwrap(), ["a.rs", "-r"]);
}

#[test]
fn repeated_options_are_rejected_without_consuming_input() {
    for (key, second) in [
        (["-f", "--filetype"], "-f"),
        (["-f", "--filetype"], "--filetype"),
        (["-c", "--config"], "-c"),
    ] {
        let mut j = Jargon::from_vec(vec!["ox", key[0], "Lua", second, "Rust", "a.rs"]);
        let before = j.clone();
        assert!(
            j.option_arg::<String, _>(key)
                .unwrap_err()
                .to_string()
                .contains("Duplicate")
        );
        assert!(j.result_arg::<String, _>(key).is_err());
        assert_eq!(j, before);
    }
}
