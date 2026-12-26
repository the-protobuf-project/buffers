# Repository automation

## Dependabot

Dependabot pull requests are not auto-merged: walle (the tpp-walle GitHub App)
routes them to Infra & Devops, and a person merges once CI is green.

Every update type, including majors, waits for that person. `kiln-abi` is the
contract this plugin is built on, and a new version of it is the dependency change
most likely to alter *generated output* rather than break the build; the golden,
baseline and toolchain tests that run on every pull request are what show it.

Minor and patch updates are grouped into one weekly pull request; majors arrive
individually, so a group diff is never the place a breaking bump hides.

## When this repository goes public

Branch protection becomes available, and is worth adding as defence in depth,
since it stops a *human* merging past red CI:

```sh
gh api -X PUT repos/the-protobuf-project/buffers/branches/main/protection \
  --input .github/branch-protection.json
```

The contexts in that file are the job `name:` fields the workflows report. Verify
with:

```sh
gh api repos/the-protobuf-project/buffers/branches/main/protection/required_status_checks \
  --jq '.contexts'
```

## Release

Tagging `v*` triggers one workflow, and it publishes no binaries:

| Workflow | Does |
|---|---|
| `publish.yaml` | `buf push`: the `buffers.v1` vocabulary to the BSR |

`release-rust.yaml` is run by hand with a version. It builds both binaries for 6
platforms, `checksums.txt` and the Homebrew cask, and keeps them as workflow
artifacts. Making the GitHub release and committing the cask to the org tap are
steps no workflow does yet (docs/on-kiln.md, "Before releasing").

`publish.yaml` needs a repository secret, set under Settings → Secrets and variables → Actions:

- `BUF_TOKEN` — a BSR token with write access to the organization

`BUF_TOKEN` is the only env var `buf` reads for BSR credentials, so `publish.yaml`
must export it under exactly that name. The repo also carries a `BCR_PUBLISH_TOKEN`
secret for the Bazel Central Registry; it is a different registry and is not a
substitute — exporting it to `buf push` yields "you are not authenticated for
buf.build".
