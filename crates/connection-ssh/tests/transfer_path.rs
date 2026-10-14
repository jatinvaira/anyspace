use anyspace_connection_ssh::SshProfile;

#[tokio::test]
async fn scp_rejects_parent_path() {
    let profile = SshProfile {
        id: "t".into(),
        user: "u".into(),
        host: "h".into(),
        port: 22,
        identity_file: "/tmp/id".into(),
        known_hosts_file: "/tmp/kh".into(),
        jump_host: None,
    };
    let err = anyspace_connection_ssh::scp_from_remote(
        &profile,
        "ws",
        "../escape",
        std::path::Path::new("/tmp/out"),
    )
    .await
    .expect_err("should fail");
    assert!(err.contains("outside_root"));
}
