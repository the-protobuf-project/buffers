#!/bin/sh
# Checks the Go option stubs that Go users import:
#   github.com/the-protobuf-project/buffers/plugin/pb/bufferspbv1
#
# The stubs are the one Go surface that stays after the Go generator is gone, so
# this check must pass today and after the removal. It checks, in order:
#   1. ./plugin/pb/... builds and vets.
#   2. the package depends only on the standard library and
#      google.golang.org/protobuf (and, of course, on itself).
#   3. "go doc -all" of the package has every line of the BASE_TAG release (default
#      v0.2.4), in the same order, so no exported name, field or comment was lost or
#      changed. An option added since, such as erpc_id, adds lines, which are printed.
#
# Step 3 reads the tag with git and runs Go with GOPROXY=off. The modules it needs
# are downloaded before it, unless the module cache has them (a new CI machine
# has none).
#
# Run from anywhere inside the repository:  sh scripts/check-go-stubs.sh
# Needs: go, git, and the tag in the local clone (git fetch --tags in CI).
set -eu

PKG_MODULE=github.com/the-protobuf-project/buffers
PKG=$PKG_MODULE/plugin/pb/bufferspbv1
PROTOBUF_MODULE=google.golang.org/protobuf
BASE_TAG=${BASE_TAG:-v0.2.4}

fail() {
	echo "check-go-stubs: FAIL: $*" >&2
	exit 1
}

step() {
	echo "check-go-stubs: $*"
}

root=$(git rev-parse --show-toplevel) || fail "not inside a git repository"
cd "$root"

command -v go >/dev/null 2>&1 || fail "go is not on PATH"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

# 1. Build and vet.
step "go build ./plugin/pb/..."
go build ./plugin/pb/... || fail "go build ./plugin/pb/... failed"
step "go vet ./plugin/pb/..."
go vet ./plugin/pb/... || fail "go vet ./plugin/pb/... failed"

# 2. Dependencies. One line per non-standard package: "IMPORT_PATH MODULE_PATH".
step "dependencies of ./plugin/pb/... (standard library and $PROTOBUF_MODULE only)"
go list -deps -f '{{if not .Standard}}{{.ImportPath}} {{with .Module}}{{.Path}}{{end}}{{end}}' \
	./plugin/pb/... >"$tmp/deps.txt" || fail "go list -deps failed"
# Blank lines are the standard library; they are fine.
sed '/^$/d' "$tmp/deps.txt" >"$tmp/deps.nonstd"
if [ ! -s "$tmp/deps.nonstd" ]; then
	fail "go list -deps printed no packages; is ./plugin/pb/... empty?"
fi
bad=$(awk -v own="$PKG_MODULE" -v pb="$PROTOBUF_MODULE" '
	{
		mod = $2
		if (mod == pb) next
		# Only the stub packages of this module may appear, nothing else of it.
		if (mod == own && index($1, own "/plugin/pb/") == 1) next
		print
	}' "$tmp/deps.nonstd")
if [ -n "$bad" ]; then
	echo "$bad" >&2
	fail "a stub package depends on something other than the standard library and $PROTOBUF_MODULE"
fi
n=$(wc -l <"$tmp/deps.nonstd" | tr -d ' ')
step "ok: $n non-standard packages, all from $PROTOBUF_MODULE or plugin/pb"

# 3. Exported API against the base tag.
step "go doc -all against $BASE_TAG"
git rev-parse --verify --quiet "refs/tags/$BASE_TAG^{commit}" >/dev/null ||
	fail "tag $BASE_TAG is not in this clone (run: git fetch --tags)"

# The old tree: only the stubs, under a go.mod that needs nothing but protobuf,
# so the old generator's dependencies never have to be present.
old="$tmp/old"
mkdir -p "$old"
git archive "$BASE_TAG" plugin/pb | tar -x -C "$old" ||
	fail "cannot read plugin/pb at $BASE_TAG"
[ -d "$old/plugin/pb/bufferspbv1" ] || fail "$BASE_TAG has no plugin/pb/bufferspbv1"

pb_version=$(go list -m -f '{{.Version}}' "$PROTOBUF_MODULE") ||
	fail "cannot find $PROTOBUF_MODULE in go.mod"
go_version=$(go list -m -f '{{.GoVersion}}' "$PKG_MODULE") ||
	fail "cannot read the go directive of go.mod"
{
	echo "module $PKG_MODULE"
	echo
	echo "go $go_version"
	echo
	echo "require $PROTOBUF_MODULE $pb_version"
} >"$old/go.mod"
cp go.sum "$old/go.sum" || fail "cannot read go.sum"
# go doc reads the go.mod of every module in the graph, more than a build does. The
# download runs in the old tree, because it adds lines to go.sum.
(cd "$old" && go mod download all) || fail "go mod download all failed"

(cd "$old" && GOPROXY=off go doc -all "$PKG") \
	>"$tmp/doc.old" 2>"$tmp/doc.old.err" ||
	{ cat "$tmp/doc.old.err" >&2; fail "go doc failed on $BASE_TAG"; }
GOPROXY=off go doc -all "$PKG" >"$tmp/doc.new" 2>"$tmp/doc.new.err" ||
	{ cat "$tmp/doc.new.err" >&2; fail "go doc failed on the working tree"; }

[ -s "$tmp/doc.old" ] || fail "go doc printed nothing for $BASE_TAG"
# gofmt aligns the fields of a struct again when one is added, so blanks do not count.
diff -b "$tmp/doc.old" "$tmp/doc.new" >"$tmp/doc.diff" || true
if grep -q '^<' "$tmp/doc.diff"; then
	cat "$tmp/doc.diff" >&2
	fail "the exported API of $PKG lost or changed lines of $BASE_TAG"
fi
sed -n 's/^> /check-go-stubs: added: /p' "$tmp/doc.diff"
step "ok: go doc -all has every line of $BASE_TAG ($(wc -l <"$tmp/doc.new" | tr -d ' ') lines)"

step "PASS"
