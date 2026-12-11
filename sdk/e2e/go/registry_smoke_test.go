package e2ego_test

import (
	"encoding/json"
	"strings"
	"testing"

	cytcompressor "github.com/qdrddr/cyt-tool-compressor/sdk/go/v2"
)

func TestTransformSkippedFromStagingModule(t *testing.T) {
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
		t.Fatalf("expected equivalent body on skip, got %s", bodyOut)
	}
	if !strings.Contains(reportOut, "skipped") {
		t.Fatalf("report: %s", reportOut)
	}
}
