package cytcompressor_test

import (
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"testing"

	cytcompressor "github.com/qdrddr/cyt-tool-compressor/sdk/go/v2"
)

func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	return filepath.Clean(filepath.Join(dir, "..", ".."))
}

func ensureLibBuilt(t *testing.T) {
	t.Helper()
	root := repoRoot(t)
	cmd := exec.Command("cargo", "build", "-p", "cyt-tool-compressor", "--features", "ffi")
	cmd.Dir = root
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Skipf("skip Go FFI test (cargo build failed): %v\n%s", err, out)
	}
}

func TestTransformSkipped(t *testing.T) {
	ensureLibBuilt(t)
	body := `{"messages":[{"role":"user","content":[{"type":"tool_result","content":"x"}]}],"tools":[{"name":"mcp__a__b","input_schema":{}}]}`
	bodyOut, reportOut, err := cytcompressor.Transform("anthropic/message", body, "")
	if err != nil {
		t.Fatal(err)
	}
	var report map[string]any
	if err := json.Unmarshal([]byte(reportOut), &report); err != nil {
		t.Fatal(err)
	}
	if report["status"] != "skipped" {
		t.Fatalf("expected skipped, got %v", report["status"])
	}
	var bodyParsed map[string]any
	if err := json.Unmarshal([]byte(body), &bodyParsed); err != nil {
		t.Fatal(err)
	}
	var outParsed map[string]any
	if err := json.Unmarshal([]byte(bodyOut), &outParsed); err != nil {
		t.Fatal(err)
	}
	outJSON, _ := json.Marshal(outParsed)
	inJSON, _ := json.Marshal(bodyParsed)
	if string(outJSON) != string(inJSON) {
		t.Fatalf("expected equivalent body on skip")
	}
}
