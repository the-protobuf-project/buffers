//! The recorded runs: one line of `cases/NAME/runs` is `RUNID HOST PARAMS`.

use crate::model::cases::baseline;
use std::fs;

/// One recorded run.
#[derive(Clone, Debug)]
pub struct Run {
    /// The case.
    pub case: String,
    /// The name of the run.
    pub name: String,
    /// The host: protoc, buf, kiln, cli or plugin.
    pub host: String,
    /// The parameter string, empty for `-` or none.
    pub params: String,
}

/// Reads every run of every case, in case order and file order. A line that has
/// no host is an error: nothing is skipped without being said.
pub fn all_runs() -> Vec<Run> {
    let dir = baseline().join("cases");
    let mut cases: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    cases.sort();
    let mut out = Vec::new();
    for case in cases {
        let path = dir.join(&case).join("runs");
        let text =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let mut it = line.splitn(3, ' ');
            let (Some(name), Some(host)) = (it.next(), it.next()) else {
                panic!("{}: a run line needs a name and a host: {line:?}", path.display());
            };
            let params = it.next().unwrap_or("").trim();
            out.push(Run {
                case: case.clone(),
                name: name.into(),
                host: host.into(),
                params: if params == "-" { String::new() } else { params.into() },
            });
        }
    }
    out
}

/// The target a parameter string selects: the value of the last `target=`
/// entry, as the plugin's flag set takes it.
pub fn effective_target(params: &str) -> Option<&str> {
    params.split(',').filter_map(|t| t.strip_prefix("target=")).next_back()
}

/// How many runs the baseline has for a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// Lines of every host that hold `target=NAME`.
    pub all_hosts: usize,
    /// Runs of host protoc with an entry `target=NAME`.
    pub protoc_any: usize,
    /// Runs of host protoc whose last `target=` is NAME: the runs that are compared.
    pub protoc: usize,
}

/// Counts the runs of a target.
pub fn counts(name: &str) -> Counts {
    let want = format!("target={name}");
    let runs = all_runs();
    let protoc = || runs.iter().filter(|r| r.host == "protoc");
    Counts {
        all_hosts: runs.iter().filter(|r| r.params.contains(&want)).count(),
        protoc_any: protoc().filter(|r| r.params.split(',').any(|t| t == want)).count(),
        protoc: protoc().filter(|r| effective_target(&r.params) == Some(name)).count(),
    }
}

/// The runs of host protoc that are compared for a target.
pub fn runs_of(name: &str) -> Vec<Run> {
    all_runs()
        .into_iter()
        .filter(|r| r.host == "protoc" && effective_target(&r.params) == Some(name))
        .collect()
}
