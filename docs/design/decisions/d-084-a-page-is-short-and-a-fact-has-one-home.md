---
status: accepted
date: 2026-12-28
---

# D-084: A page is short enough to be read whole, and a fact has one home

## Context

On a store of 217 pages in use, the same facts stood on many pages, and the copies did not agree. Its longest pages held 28,000 characters and more, much of it over, and agents read them in pieces. `pinax review` lists long pages by their lines, and passes over a page whose paragraphs are each one long line.

The store was put in order on 2026-12-28, by agents, in a copy, each part checked by another agent against what stood before:

| | Before | After |
|---|---|---|
| Copies of a fact replaced by a link | | about 375 |
| Pages past 12,000 characters | 23 | 7, six of them how-tos and one a directory, left on purpose |
| Facts checked, and lost for good | | about 1,700, none (6 were lost and put back) |
| Disagreements found and written down with both sources | | about 20 |
| Facts told in answer to six questions asked twice, of 114 | 86 | 79 |
| Dollars a question | 1.59 | 1.18 |

So answers cost a quarter less and told a little less, since an agent opens as many pages as before and each holds less. So ST211 has the manual say how many to open.

**What the manual says of a search, tried the same day** on the store as put in order, six questions, two runs of each text but where one is said; the facts are counted by a second agent, blind:

| The manual | Runs that used `pinax find` | Facts told, of 57 | Dollars a question |
|---|---|---|---|
| "search the store for it" | 1 of 12 | 35 (one run) | 0.71 |
| two or three wordings, "open the first pages" | 11 of 12 | 34 (one run) | 0.65 |
| the same, "open the first ten and the first five", and the same line printed by the search | 11 of 12 | 38 and 38 | 0.88 |

The last is the text of ST211, given at the end as it was tried: another wording is another trial. It is a small gain, on one store. The requests and scripts are kept outside the repository, since they are of a private store.

## Decision

1. **A fact is written in full on one page; the others link to it**, with no status and no figure of their own. A copy is what goes out of date.
2. **A page holds what is true now, in at most 12,000 characters** under its frontmatter: a setting. A page that is long on purpose says so in a field, a mark and no second limit, so that it is not named at each review. The frontmatter is not counted: it is Pinax's, and nobody shortens it.
3. **What is over goes to the page's history**, one page beside it, whose older part is split by year when it is too long itself: a past year does not change any more, and nobody has to choose where an entry goes. A history is an ordinary page, done, known by its name and its parent: no kind, no field. The page links to each of its histories and each names the page as its parent, and the review lists one that its page does not link to: asked on 2026-12-28 whether a page links to its history, and agreed that day with this check, since otherwise a reader of the page does not learn that there is more.
4. **The review lists both, long pages and histories nobody links to; nothing refuses.** A commit is not stopped for a long page: whoever changed one line of it is not the one to split it.
5. **What a record is (done, dropped, archived, an event, a digest) is said once, by Pages**, which owns a page's kind and status. Search decided it alone for its two groups; Attention needs the same to leave records out, and may not read Search. This changes what the declaration says Pages and Search own, and Search no longer reads Pages' `discover` and `page`.
6. **The search prints how to read it, first**: agents cut long output at its end.
7. **A round puts a subject in order: an agent does it and another checks it.** (Agreed 2026-12-28: the agent does the round and shows it, asking only what no source settles; the other pages carry a link and never a status; a second agent checks a large round. Asked for the same day: a skill that drives it, for the whole store, for a topic or for both, and the contradictions it finds as things to do, tasks and questions for people.) In the round of 2026-12-28 the second agent found 6 facts gone, some sentences that said more or less than their source, and 25 links to a page that did not say what it was cited for. It is a text of the manual, and adds no command. It replaces what the lint pass said of the text of pages, where a split was proposed first and a contradiction was only flagged: asking for a round is the approval, and the newest dated source settles a disagreement, or both are written down.

## Rejected

- **Pinax recalling pages by itself at each message**: 38 facts of 54 against 34 without, one run each, but it is not wanted: a session is sent to the store by the person, and there it searches (2026-12-28).
- **A page and its history shown as one in the web app**: a link does; it can follow if it is missed.
- **A stop at commit for a line another page has already**: over 189 past commits it matched in 42, and about half of what it matched was no copy.
- **A command that lists lines two pages have alike**, for a round to start from. Before the round of 2026-12-28 it found true copies; after it, 529 pairs were still as alike, and those looked at were names, the words of links and set phrases. It would never fall silent, and it is a comparison of our own where `pinax find` serves.
- **A command that lists the values (numbers, dates, tickets, links) a change took off every page.** It was tried on that round: of 5,676 values on the lines removed it named 41, nearly all of them paths and channels. It would need a way to read any past commit and a place in the map, for little.
- **A limit in lines**: what is there now.

## Costs

One more line at the head of each search, and more pages opened: about 0.17 dollars a question in the trial.

## Reversal

If agents open the pages listed and tell no more for it, the numbers go from the text. The limit is a setting.

## Amended on 2026-12-31: a shorter search, and no number of pages to open

**Decided by a person, 2026-12-31**: a search gives one excerpt and the path of each page, looks in the log and in `raw/` too, and no longer asks for the first ten and five pages to be opened: the agent searches in two or three wordings, puts the pages together, and opens each that could matter once. No option takes several wordings in one search.

What was tried: twenty-four agents, five questions, a store in use with its words alone, half with the search of that day and half with a shorter one: ten and five pages, an excerpt of 160 characters each, the paths, several wordings in one search, and a text that leaves the choice of what to open to the agent. The facts were counted by a judge that did not know which was which.

| | the search of that day | the shorter one |
|---|---|---|
| facts told, of 152 | 136 | 139 |
| facts told wrongly | 4 | 5 |
| searches a question | 3.42 | 1.67 |
| uses of `grep` over the store a question | 5.08 | 5.67 |
| pages opened a question | 20.3 | 20.1 |
| runs whose output was cut | 6 of 12 | 2 of 12 |
| dollars a question | 0.90 | 0.78 |

So it costs less and tells as much, and no more is claimed. It did not lessen the use of `grep`, much of which was on the log, on `raw/` and inside pages found already; that the first two are searched now was not tried, nor was the shorter list without its several wordings. Meaning (D-081) stays out: about nine facts in ten were told with words alone.

## The text that was tried

In the manual, where it says how a question is answered:

> **Anything about a subject starts with `pinax find`**, before you answer, advise or write:
>
> 1. **Search it in two or three wordings**, each a few words: the subject, the words its people use, and what is being done
>    about it (`pinax find "CI runners queue"`, `pinax find "merge train capacity"`). One wording misses pages.
> 2. **Open whole the first ten pages of `Current` and the first five of `Records`**, of all your searches together, whatever
>    their excerpts say: an excerpt does not show what else the page holds. Pages are short, and one command prints several.
>    Open too what a page links to for a fact you need, and search again when something new comes up.
> 3. **Tell each fact that would change what the person does**, what is missing among them: no owner, no decision, no answer.
>    When you tell how something stands, tell what is being done about it, and the date. Where pages disagree, give both.
> 4. **Say how old it is** (`verified`, the dates in the text); when it may have moved, look first at the source the page's
>    `## Tracker` names, or say you could not. **Name the pages you were shown and did not open** when one may matter.

The line the search prints first:

> Excerpts only: open whole the first ten of Current and the first five of Records before you answer, and search once more in other words.
