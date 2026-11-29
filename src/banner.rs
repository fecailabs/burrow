const ART: &str = r"
 _
| |__  _   _ _ __ _ __ _____      __
| '_ \| | | | '__| '__/ _ \ \ /\ / /
| |_) | |_| | |  | | | (_) \ V  V /
|_.__/ \__,_|_|  |_|  \___/ \_/\_/
";

pub fn render(version: &str, color: bool) -> String {
    let tag = format!("        github.com/fecailabs  v{version}");
    if color {
        format!("\x1b[36m{ART}\x1b[0m\x1b[90m{tag}\x1b[0m\n")
    } else {
        format!("{ART}{tag}\n")
    }
}
