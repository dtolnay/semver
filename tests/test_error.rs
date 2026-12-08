use semver::{Version, VersionReq};

#[test]
fn test_error_equality() {
    let a = Version::parse("1.0").unwrap_err();
    let b = Version::parse("1.0").unwrap_err();
    let c = Version::parse("1.0.0-").unwrap_err();

    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_eq!(
        VersionReq::parse(">=").unwrap_err(),
        VersionReq::parse(">=").unwrap_err()
    );
}
