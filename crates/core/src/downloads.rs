//! When a download is complete. Browsers write to a file with an ending of their own and give it its name at the end.

const UNFINISHED: [&str; 7] = [".crdownload", ".part", ".partial", ".opdownload", ".download", ".!ut", ".!qb"];

fn unfinished(name: &str) -> bool {
    let name = name.to_lowercase();
    UNFINISHED.iter().any(|e| name.ends_with(e)) || name.ends_with(".tmp")
}
/// Whether a file that was called `from` and is now called `to` has just been downloaded.
pub fn complete(from: &str, to: &str) -> bool {
    unfinished(from) && !unfinished(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_when_it_gets_its_name() {
        assert!(complete("Unconfirmed 482913.crdownload", "report.pdf"));
        assert!(complete("setup.x7Kd.exe.part", "setup.exe"));
        assert!(!complete("Unconfirmed 482913.crdownload", "report.pdf.crdownload"), "still on its way");
        assert!(!complete("report.pdf", "report (old).pdf"), "somebody tidies up");
        assert!(!complete("~WRL0001.tmp", "~WRL0002.tmp"));
    }
}
