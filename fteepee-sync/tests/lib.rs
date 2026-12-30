use fteepee_sync::Client;
use testcontainers::{
    Container, GenericImage, ImageExt,
    core::{IntoContainerPort, WaitFor, wait::LogWaitStrategy},
    runners::SyncRunner,
};

#[test]
fn integration_test_successful_login() {
    let container = ftp_container();

    let addr = format!("0.0.0.0:{}", container.get_host_port_ipv4(21).unwrap());

    let mut client = Client::connect(addr).unwrap();

    client.login("user", "pass").unwrap();
}

#[test]
#[should_panic]
fn integration_test_unsuccessful_login() {
    let container = ftp_container();

    let addr = format!("0.0.0.0:{}", container.get_host_port_ipv4(21).unwrap());

    let mut client = Client::connect(addr).unwrap();

    client.login("anonymous", "coward").unwrap();
}

fn ftp_container() -> Container<GenericImage> {
    GenericImage::new("stilliard/pure-ftpd", "latest")
        .with_exposed_port(21.tcp())
        .with_wait_for(WaitFor::Log(LogWaitStrategy::stdout("Starting Pure-FTPd:")))
        .with_env_var("FTP_USER_NAME", "user")
        .with_env_var("FTP_USER_PASS", "pass")
        .with_env_var("FTP_USER_HOME", "/home/user")
        .start()
        .expect("Failed to start pure-ftpd")
}
