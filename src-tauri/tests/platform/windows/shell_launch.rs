use std::io;

use eclipse::platform::windows::shell_launch::{open_through_explorer, ShellRequest, SHOW_HIDDEN};

#[test]
fn a_missing_program_is_refused_before_asking_explorer() {
    let request = ShellRequest { exe: r"C:\Synthetic\missing\RiotClientServices.exe".into(), args: String::new(), directory: r"C:\Synthetic\missing".into(), show: SHOW_HIDDEN };
    assert_eq!(open_through_explorer(&request).unwrap_err().kind(), io::ErrorKind::NotFound);
}
