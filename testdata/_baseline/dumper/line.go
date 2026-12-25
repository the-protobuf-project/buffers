package main

import (
	"fmt"
	"strings"
)

// line accumulates one output line as a kind followed by key=value tokens.
type line struct {
	// b holds the text written so far.
	b strings.Builder
}

// newLine starts a line with the given kind word.
func newLine(kind string) *line {
	l := &line{}
	l.b.WriteString(kind)
	return l
}

// s adds a string attribute, Go-quoted.
func (l *line) s(key, v string) *line {
	fmt.Fprintf(&l.b, " %s=%q", key, v)
	return l
}

// n adds a numeric attribute in its natural decimal form.
func (l *line) n(key string, v any) *line {
	fmt.Fprintf(&l.b, " %s=%d", key, v)
	return l
}

// t adds a boolean attribute as true or false.
func (l *line) t(key string, v bool) *line {
	fmt.Fprintf(&l.b, " %s=%t", key, v)
	return l
}

// l adds a list of strings as [\"a\" \"b\"], empty as [].
func (l *line) l(key string, v []string) *line {
	q := make([]string, len(v))
	for i, x := range v {
		q[i] = fmt.Sprintf("%q", x)
	}
	fmt.Fprintf(&l.b, " %s=[%s]", key, strings.Join(q, " "))
	return l
}

// String returns the finished line.
func (l *line) String() string { return l.b.String() }

// widthName spells an enum underlying width, which protokit gives no String.
func widthName(w uint8) string {
	names := []string{"unspecified", "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64"}
	if int(w) < len(names) {
		return names[w]
	}
	return fmt.Sprintf("unknown(%d)", w)
}
