use variant::{Kind, Permission};

fn p(plugin: &str, kind: Kind) -> Permission {
    Permission {
        plugin: plugin.into(),
        kind,
    }
}

#[test]
fn parses() {
    assert_eq!(
        Permission::parse("core:default"),
        Ok(p("core", Kind::Default))
    );
    assert_eq!(
        Permission::parse("dialog:allow-open"),
        Ok(p("dialog", Kind::Allow("open".into())))
    );
    assert_eq!(
        Permission::parse("subs:deny-delete-all"),
        Ok(p("subs", Kind::Deny("delete-all".into())))
    );
    assert_eq!(
        Permission::parse("fs:read-all"),
        Ok(p("fs", Kind::Set("read-all".into())))
    );
    for bad in [
        "core",
        ":default",
        "core:",
        "a:b:c",
        "Core:default",
        "fs:allow-",
        "fs:deny-",
        "fs:read all",
    ] {
        assert_eq!(Permission::parse(bad), Err("bad permission"), "{bad}");
    }
}
