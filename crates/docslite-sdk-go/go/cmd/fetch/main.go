// Command fetch populates lib/libdocslite_sdk_go.a for the current platform.
//
// It prefers a local cargo build (`target/<triple>/release/` or
// `target/release/` found by walking up from the working directory) and
// otherwise downloads the prebuilt staticlib from the latest GitHub release.
package main

import (
	"bytes"
	"fmt"
	"io"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
)

const releaseBase = "https://github.com/hieudoanm/docslite/releases/latest/download"

func rustTarget(goos, goarch string) string {
	switch goos + "/" + goarch {
	case "darwin/arm64":
		return "aarch64-apple-darwin"
	case "darwin/amd64":
		return "x86_64-apple-darwin"
	case "linux/amd64":
		return "x86_64-unknown-linux-gnu"
	case "linux/arm64":
		return "aarch64-unknown-linux-gnu"
	case "windows/amd64":
		return "x86_64-pc-windows-gnu"
	}
	return ""
}

func main() {
	target := rustTarget(runtime.GOOS, runtime.GOARCH)
	if target == "" {
		fatal("unsupported platform %s/%s", runtime.GOOS, runtime.GOARCH)
	}

	libDir := "lib"
	if err := os.MkdirAll(libDir, 0o755); err != nil {
		fatal("mkdir %s: %v", libDir, err)
	}
	dest := filepath.Join(libDir, "libdocslite_sdk_go.a")

	if src := findLocal(target); src != "" {
		if err := copyFile(src, dest); err != nil {
			fatal("copy %s: %v", src, err)
		}
		if err := stripLLVM(dest); err != nil {
			fatal("%v", err)
		}
		fmt.Printf("docslite-sdk-go: copied %s -> %s\n", src, dest)
		return
	}

	url := fmt.Sprintf("%s/libdocslite_sdk_go-%s.a", releaseBase, target)
	fmt.Printf("docslite-sdk-go: downloading %s\n", url)
	resp, err := http.Get(url)
	if err != nil {
		fatal("download: %v", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		fatal("download %s: %s", url, resp.Status)
	}
	f, err := os.Create(dest)
	if err != nil {
		fatal("create %s: %v", dest, err)
	}
	defer f.Close()
	if _, err := io.Copy(f, resp.Body); err != nil {
		fatal("write %s: %v", dest, err)
	}
	fmt.Printf("docslite-sdk-go: wrote %s\n", dest)
}

// findLocal walks up from the working directory looking for a cargo
// target dir containing the staticlib for this platform.
func findLocal(target string) string {
	for dir, err := os.Getwd(); err == nil; dir = filepath.Dir(dir) {
		for _, p := range []string{
			filepath.Join(dir, "target", target, "release", "libdocslite_sdk_go.a"),
			filepath.Join(dir, "target", "release", "libdocslite_sdk_go.a"),
		} {
			if st, err := os.Stat(p); err == nil && !st.IsDir() {
				return p
			}
		}
		if filepath.Dir(dir) == dir {
			break
		}
	}
	return ""
}

// stripLLVM removes __LLVM sections from a locally built staticlib — Go's
// cgo linker rejects them. No-op for prebuilt release downloads (already
// stripped) and for archives without them.
func stripLLVM(path string) error {
	b, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	if !bytes.Contains(b, []byte("__LLVM")) {
		return nil
	}
	script := findUp("crates/docslite-sdk-go/strip-bitcode.sh")
	if script == "" {
		return fmt.Errorf("%s contains __LLVM sections and crates/docslite-sdk-go/strip-bitcode.sh was not found", path)
	}
	fmt.Printf("docslite-sdk-go: stripping LLVM sections via %s\n", script)
	return exec.Command("sh", script, path, path).Run()
}

// findUp walks up from the working directory looking for relPath.
func findUp(relPath string) string {
	for dir, err := os.Getwd(); err == nil; dir = filepath.Dir(dir) {
		p := filepath.Join(dir, relPath)
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p
		}
		if filepath.Dir(dir) == dir {
			break
		}
	}
	return ""
}

func copyFile(src, dst string) error {
	in, err := os.Open(src)
	if err != nil {
		return err
	}
	defer in.Close()
	out, err := os.Create(dst)
	if err != nil {
		return err
	}
	defer out.Close()
	_, err = io.Copy(out, in)
	return err
}

func fatal(format string, args ...any) {
	fmt.Fprintf(os.Stderr, "fetch: "+format+"\n", args...)
	os.Exit(1)
}
