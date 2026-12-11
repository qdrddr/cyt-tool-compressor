// Command cyt-tc-native-ensure builds cyt-tool-compressor with the FFI feature for CGO consumers.
package main

import (
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
)

func main() {
	repo := flag.String("repo", "", "Path to cyt-tool-compressor repo root (default: auto)")
	flag.Parse()
	root, err := resolveRepo(*repo)
	if err != nil {
		fmt.Fprintf(os.Stderr, "cyt-tc-native-ensure: %v\n", err)
		os.Exit(1)
	}
	cmd := exec.Command("cargo", "build", "-p", "cyt-tool-compressor", "--features", "ffi")
	cmd.Dir = root
	cmd.Stdout = os.Stdout
	cmd.Stderr = os.Stderr
	if err := cmd.Run(); err != nil {
		os.Exit(1)
	}
	fmt.Printf("built static lib under %s/target/debug (or release if you set CARGO_PROFILE)\n", root)
}

func resolveRepo(explicit string) (string, error) {
	if explicit != "" {
		return filepath.Clean(explicit), nil
	}
	_, file, _, ok := runtime.Caller(0)
	if !ok {
		return "", fmt.Errorf("cannot locate sdk path")
	}
	// sdk/go/cmd/cyt-tc-native-ensure -> repo root
	return filepath.Clean(filepath.Join(filepath.Dir(file), "..", "..", "..", "..", "..")), nil
}
