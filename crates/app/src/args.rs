//! ファイルを開くときの引数。`--provider` は、それより後のファイルに使うサービスを指定する。

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use cloudedit_core::provider::ProviderId;
use cloudedit_i18n::err;

/// 指定しない（既定のサービスを使う）ことを表す値。
const AUTO: &str = "auto";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenRequest {
    pub path: PathBuf,
    /// `None` なら既定のサービス。
    pub provider: Option<ProviderId>,
}

pub fn parse(args: &[String]) -> Result<Vec<OpenRequest>> {
    let mut provider = None;
    let mut requests = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let value = if let Some(value) = arg.strip_prefix("--provider=") {
            value
        } else if arg == "--provider" {
            iter.next().context(err!("cli-provider-missing"))?
        } else if arg.starts_with("--") {
            bail!(err!("cli-unknown-option", option = arg.as_str()));
        } else {
            requests.push(OpenRequest {
                path: PathBuf::from(arg),
                provider,
            });
            continue;
        };
        provider = if value == AUTO {
            None
        } else {
            Some(ProviderId::parse(value).with_context(|| err!("cli-bad-service", name = value))?)
        };
    }
    Ok(requests)
}

/// 起動中のインスタンスに渡す形にする。パスは絶対パスにしておく
/// （相対パスは起動したプロセスのカレントディレクトリ基準なので）。
pub fn to_forward(requests: &[OpenRequest]) -> Vec<String> {
    requests
        .iter()
        .flat_map(|r| {
            let path = std::path::absolute(&r.path).unwrap_or_else(|_| r.path.clone());
            [
                format!("--provider={}", r.provider.map_or(AUTO, ProviderId::key)),
                path.to_string_lossy().into_owned(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn provider_applies_to_following_files() {
        let parsed = parse(&strings(&[
            "a.xlsx",
            "--provider",
            "microsoft",
            "b.xlsx",
            "--provider=auto",
            "c.xlsx",
        ]))
        .unwrap();
        let providers: Vec<_> = parsed.iter().map(|r| r.provider).collect();
        assert_eq!(providers, [None, Some(ProviderId::Microsoft), None]);
        assert_eq!(parsed[1].path, PathBuf::from("b.xlsx"));
    }

    #[test]
    fn rejects_bad_options() {
        assert!(parse(&strings(&["--provider"])).is_err());
        assert!(parse(&strings(&["--provider=dropbox", "a.xlsx"])).is_err());
        assert!(parse(&strings(&["--foo"])).is_err());
    }

    #[test]
    fn forwarded_args_round_trip() {
        let requests = vec![
            OpenRequest {
                path: PathBuf::from(r"C:\a.xlsx"),
                provider: Some(ProviderId::Google),
            },
            OpenRequest {
                path: PathBuf::from(r"C:\b.xlsx"),
                provider: None,
            },
        ];
        assert_eq!(parse(&to_forward(&requests)).unwrap(), requests);
    }
}
