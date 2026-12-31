---
does: every Monday, says which pull requests are stuck and what to do about each
when: monday
reader: the owner, on the phone
asks-owner: never
expires: 2027-06-30
writes: issue
---
```sh
gh pr list --state open --limit 100 --json number,title,author,updatedAt,isDraft,reviewDecision,mergeable,labels,statusCheckRollup --jq '.[]
  | select(.updatedAt < (now - 3*86400 | todate))
  | "#\(.number) \(.title) | by \(.author.login) | \(if .isDraft then "draft" else "ready" end) | quiet since \(.updatedAt[:10]) | review: \(.reviewDecision) | \(.mergeable) | labels: \([.labels[].name] | join(",")) | red checks: \([.statusCheckRollup[] | select((.conclusion // .state) == "FAILURE") | .name // .context] | join(","))"'
```

Say which of these deserve an action today, which action, and who takes it (the owner or an agent), the most important first. A draft that has been quiet for more than two weeks: say whether to finish it or to close it. Leave out what only waits for its turn. If nothing deserves an action, stay silent.
