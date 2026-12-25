use std::io::{self, BufRead, BufReader, Write};
use std::time::Instant;

use pinax_activity::ports::{BlobId, OneByOne};
use pinax_exec::run::{Heard, RunOutcome, Says};
use pinax_gate::ports::StagedTreeError;
use pinax_kernel::relpath::RelPath;
use pinax_kernel::store::is_ciphertext;

use crate::pool::{WORKERS, parallel_map};
use crate::repo::Repo;
use crate::staged::{BlobsStopped, failure, left};

const BATCH: [&str; 3] = ["cat-file", "--batch", "--filters"];

const A_RUN: usize = 32;

pub(crate) type Smudged = Option<(usize, Vec<u8>)>;

fn after(id: &str) -> String {
    format!("after-{id}")
}

fn asked(id: &str, path: &str) -> String {
    format!("{id} {path}\n{} x\n", after(id))
}

fn answers(out: &[u8], wanted: &[(&str, &str)]) -> Vec<Smudged> {
    let mut found = Vec::new();
    let mut rest = out;
    for (id, _) in wanted {
        let Some(line) = rest.iter().position(|byte| *byte == b'\n') else { break };
        let header = String::from_utf8_lossy(&rest[..line]).into_owned();
        let end = format!("\n{} missing\n", after(id));
        let Some(at) = rest[line..].windows(end.len()).position(|bytes| bytes == end.as_bytes()) else { break };
        let size = header.strip_prefix(&format!("{id} blob ")).and_then(|size| size.parse().ok());
        let text = rest.get(line + 1..line + at).unwrap_or_default();
        found.push(size.map(|size| (size, text.to_vec())));
        rest = &rest[line + at + end.len()..];
    }
    found
}

impl Repo {
    // D-067
    pub(crate) fn smudged(
        &self,
        wanted: &[(&str, &str)],
        deadline: Option<Instant>,
    ) -> Result<Vec<Smudged>, BlobsStopped> {
        let runs: Vec<&[(&str, &str)]> = wanted.chunks(wanted.len().div_ceil(WORKERS).max(A_RUN)).collect();
        let read = match runs[..] {
            [run] => vec![Some(self.smudged_in_a_run(run, deadline))],
            _ => parallel_map(&runs, |run| self.smudged_in_a_run(run, deadline), Result::is_err),
        };
        let mut found = Vec::with_capacity(wanted.len());
        for run in read {
            let failed = || Err(StagedTreeError("a decrypting read failed".to_owned()).into());
            found.append(&mut run.unwrap_or_else(failed)?);
        }
        Ok(found)
    }

    fn smudged_in_a_run(
        &self,
        wanted: &[(&str, &str)],
        deadline: Option<Instant>,
    ) -> Result<Vec<Smudged>, BlobsStopped> {
        let mut found = Vec::with_capacity(wanted.len());
        while found.len() < wanted.len() {
            let rest = &wanted[found.len()..];
            if rest[0].1.contains('\n') {
                found.push(None);
                continue;
            }
            let rest = &rest[..rest.iter().position(|(_, path)| path.contains('\n')).unwrap_or(rest.len())];
            let input: String = rest.iter().map(|(id, path)| asked(id, path)).collect();
            let command = self.git.command(BATCH).map_err(|refused| StagedTreeError(refused.0))?.stdin(input);
            let out = match left(deadline)? {
                Some(limit) => command.timeout(limit).run(),
                None => command.run(),
            };
            let out = match out {
                RunOutcome::Ok(out) => out.stdout,
                RunOutcome::Unavailable(failed) if !failed.did_not_run() => failed.stdout,
                RunOutcome::TimedOut { .. } => return Err(BlobsStopped::Overrun),
                out => return Err(StagedTreeError(failure("cat-file", &out)).into()),
            };
            let answered = answers(&out, rest);
            let is_whole = answered.len() == rest.len();
            found.extend(answered);
            if !is_whole {
                found.push(None);
            }
        }
        Ok(found)
    }

    pub(crate) fn spoken_to(&self) -> SpokenTo<'_> {
        SpokenTo { repo: self, run: None }
    }
}

struct Run {
    says: Option<Says>,
    heard: BufReader<Heard>,
}

pub(crate) struct SpokenTo<'a> {
    repo: &'a Repo,
    run: Option<Run>,
}

impl Run {
    fn answered(&mut self, id: &str, path: &str) -> io::Result<Option<Vec<u8>>> {
        let Some(says) = &mut self.says else { return Ok(None) };
        says.write_all(asked(id, path).as_bytes())?;
        says.flush()?;
        let end = format!("{} missing\n", after(id));
        let mut out = Vec::new();
        while !out.ends_with(end.as_bytes()) {
            if self.heard.read_until(b'\n', &mut out)? == 0 {
                return Ok(None);
            }
        }
        let text = answers(&out, &[(id, path)]).pop().flatten();
        Ok(text.map(|(_, text)| text).filter(|text| !is_ciphertext(text)))
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        drop(self.says.take());
        let _ = io::copy(&mut self.heard, &mut io::sink());
    }
}

impl OneByOne for SpokenTo<'_> {
    fn read(&mut self, id: &BlobId, path: &RelPath) -> Option<Vec<u8>> {
        let (id, path) = (id.0.as_str(), path.as_str());
        if let Some(text) = self.repo.git.answers().texts.of(id, path) {
            return Some(text.clone());
        }
        if self.run.is_none() {
            let (says, heard) = self.repo.git.converse(&BATCH).ok()?;
            self.run = Some(Run { says: Some(says), heard: BufReader::new(heard) });
        }
        let text = self.run.as_mut()?.answered(id, path).ok().flatten()?;
        self.repo.remember(std::iter::once((path, id, text.clone())));
        Some(text)
    }
}
