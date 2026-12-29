---
status: accepted, amended by D-087 (recording by hand)
date: 2026-12-21
---

# D-035: The loop starts its own reviewers

Amends D-030 (a reviewer that ends without its block is no longer asked once more, nor a second one started on a fresh
brief: the loop starts it again once).

## Context

The loop wrote each reviewer's brief and the builder started the reviewer with its Agent tool (`subagent_type:
pinax-reader`), then ran `review record`, which read the reviewer's findings from the fenced JSON block its transcript
ended with. A reviewer could end without the block, or with one that did not parse: D-030 added asking it once more with
SendMessage, and a fresh reviewer on a second miss. It happened: ST100's fix reviewer was asked twice, ST103's once.
Each start, each relay and each record was a turn of the builder's, at its whole context.

Claude Code's non-interactive mode (`claude -p`) runs an agent to its end as a process: `--agent pinax-reader` with its
model and effort, `--tools` and `--allowedTools` for what it may use, `--json-schema` to hold its final answer to a
schema (validated by Claude Code, which retries the model until it conforms), `--output-format json` for the result
with its cost and usage, and `--session-id` to name the session whose transcript it writes.

## Decision

- `review run [<kind>…]` briefs the reviewers `next` names (or the kinds given), starts each through `claude -p` as the
  pinax-reader agent at its role's model and the effort its agent sets, its tools the agent's (Bash, Read, Grep, Glob)
  given explicitly (the agent's `tools:` line also names StructuredOutput, the tool a run with a schema answers by,
  which an `--agent` run is held to; a real run given `--tools` without it still answered by it), side by side, and records each from its structured output. `retro run` does the same for the
  retro's proposer.
- The schema is generated from what `review record` and `retro record` check: the severities, sizes and risk levels
  of `lib.mjs`, and the tally's measures, sizes and routes (`findingsSchema`, `proposalsSchema`).
- What it may run without asking is allowed by rule, the rest refused (`--permission-mode dontAsk`): no one is at the
  desk to be asked, and a subagent's shell went through the build session's permissions where this run has none of its
  own. So the shell is never allowed whole: only git's reading commands and the text tools none of whose flags runs
  another program (`READER_SHELL` in `lib.mjs`), each as `Bash(<command>:*)`, beside Read, Grep and Glob; and what
  writes whatever comes before it is refused (`READER_DENIED`: a redirection, git's `--output` by its shortest start; git grep, whose pager takes a program, and uniq, which writes, are left out).
- The judge is never the branch's it judges: the agent's tools, effort and prompt are read from the base's definition
  and given whole (`--agents`), and the run loads none of the checkout's settings (`--setting-sources ''`), so neither
  a rule nor a hook of the branch reaches it. A real run under these flags refused a redirection and a `--output`
  write and ran a plain reading command.
- A run that fails, ends without valid output, or gives an answer the record refuses (the checks `review record` and
  `retro record` make, which a schema cannot all say, such as a proposal named for the test suites' speed) is started
  again once; a second failure is reported with both reasons and nothing of it is recorded. No reviewer is asked once
  more.
- Each run's session, transcript and cost are kept: the recorded one's in its review, and every run's, a failed one's
  too, in the story's `reader-runs.jsonl`; the report counts each run's requests and tokens under its role from its
  transcript, as it counted a subagent's.
- `review record` still reads a reviewer started by hand from its transcript, but a missing block sends the builder to
  `review run`, never to SendMessage.
- The builder runs `review run` in the background when it may outlast the Bash tool's foreground limit, ending its turn
  until it finishes, and spends no turn relaying a reviewer.

## Amended (2026-12-24): which cache a reviewer writes

Each session the loop starts, a reviewer's or the retro's proposer's, writes its cache at the 5-minute rate:
`readerOnce` sets `FORCE_PROMPT_CACHING_5M=1` and takes out every variable of Claude Code's that sets another life for a
cache (`ENABLE_PROMPT_CACHING_1H` and its Bedrock twin, the `…PROMPT_CACHE_TTL` family), whatever the environment the loop
runs in holds. A cache written for an hour costs 2 times the input rate and one written for five minutes 1.25 times, and
is read at the same rate; a reviewer runs start to end with no one to wait for, so its requests follow each other well
inside five minutes. The builder's session, which waits on gates, reviews and CI, keeps the hour, as a person's keeps
what it had: `start` says nothing of the cache.

A docs review of the build that made the change, run by the loop as that build left it (Claude Code 2.1.355), recorded
102,552 tokens written to its cache in 8 requests, all of them at the 5-minute rate and none at the hour's. The first
four reviews of the same build, which `origin/main`'s loop ran, wrote theirs at the hour's rate, the
general one 215,052 tokens: $1.72 at Opus's rates that day, $1.08 had they been written for five minutes.

Reversed when a reviewer's requests are found more than five minutes apart often enough that writing the same context
again costs more than the hour's rate did.

## Rejected

- Keeping the builder's Agent tool and asking for a block more firmly: the miss is the model's, and only a schema
  enforced by the runner removes it.
- A reviewer started by the loop through the API directly: it would need its own tools, permissions and records, all
  of which Claude Code already gives.

## Costs

Each reviewer starts Claude Code afresh (its own system prompt, no share of the builder's cache). The loop now depends
on `claude`'s flags (`--agent`, `--json-schema`, `--output-format json`, `--session-id`), which a change to Claude Code
could break; the loop's tests stand it in with a fake that follows those flags.

## Reversal

A reviewer's cost per review rising past the health threshold against the subagent reviews before it, or runs failing
twice more often than reviewers missed their block before (ST100's and ST103's), reverses it.
