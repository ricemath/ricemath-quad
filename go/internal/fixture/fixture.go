// Package fixture reads the shared tab-separated quadrature fixtures.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table contains column names and data rows, without comment lines.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a table and rejects rows whose width differs from its header.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers supply local fixture paths, including test temporary files.
	if err != nil {
		return nil, err
	}
	table := &Table{}
	for _, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields, want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	return table, nil
}

// Col returns the column index, or -1 if the column is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash denotes a missing value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a comma-separated list; a dash denotes no values.
func Floats(field string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, ",")
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, err
		}
		values[i] = v
	}
	return values, nil
}
