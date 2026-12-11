// Package cytcompressor wraps the cyt-tool-compressor C FFI.
//
// Build the Rust static library first:
//
//	cargo build -p cyt-tool-compressor --features ffi
package cytcompressor

/*
#cgo CFLAGS: -I${SRCDIR}/../c/include
#cgo linux,amd64 LDFLAGS: -L${SRCDIR}/native/x86_64-unknown-linux-gnu -L${SRCDIR}/../../target/x86_64-unknown-linux-gnu/release -L${SRCDIR}/../../target/debug -lcyt_tool_compressor -lstdc++ -lpthread -ldl -lm
#cgo linux,arm64 LDFLAGS: -L${SRCDIR}/native/aarch64-unknown-linux-gnu -L${SRCDIR}/../../target/aarch64-unknown-linux-gnu/release -L${SRCDIR}/../../target/debug -lcyt_tool_compressor -lstdc++ -lpthread -ldl -lm
#cgo darwin,amd64 LDFLAGS: -L${SRCDIR}/native/x86_64-apple-darwin -L${SRCDIR}/../../target/x86_64-apple-darwin/release -L${SRCDIR}/../../target/debug -lcyt_tool_compressor -lc++ -framework Security -framework SystemConfiguration -framework CoreFoundation
#cgo darwin,arm64 LDFLAGS: -L${SRCDIR}/native/aarch64-apple-darwin -L${SRCDIR}/../../target/aarch64-apple-darwin/release -L${SRCDIR}/../../target/debug -lcyt_tool_compressor -lc++ -framework Security -framework SystemConfiguration -framework CoreFoundation
#cgo windows,amd64 LDFLAGS: -L${SRCDIR}/native/x86_64-pc-windows-msvc -lcyt_tool_compressor
#cgo windows,arm64 LDFLAGS: -L${SRCDIR}/native/aarch64-pc-windows-msvc -lcyt_tool_compressor
#include <stdlib.h>
#include "cyt_tool_compressor.h"
*/
import "C"
import (
	"errors"
	"fmt"
	"unsafe"
)

const ok = 0

// Transform runs tool compression on a JSON request body.
func Transform(protocol string, requestJSON string, optionsJSON string) (bodyJSON string, reportJSON string, err error) {
	cProtocol := C.CString(protocol)
	defer C.free(unsafe.Pointer(cProtocol))
	cRequest := C.CString(requestJSON)
	defer C.free(unsafe.Pointer(cRequest))
	var cOptions *C.char
	if optionsJSON != "" {
		cOptions = C.CString(optionsJSON)
		defer C.free(unsafe.Pointer(cOptions))
	}
	var outBody, outReport *C.char
	code := C.cyt_tc_transform(cProtocol, cRequest, cOptions, &outBody, &outReport)
	if code != ok {
		if msg := C.cyt_tc_get_last_error(); msg != nil {
			return "", "", errors.New(C.GoString(msg))
		}
		return "", "", fmt.Errorf("cyt_tc_transform failed: %d", int(code))
	}
	defer C.cyt_tc_free_string(outBody)
	defer C.cyt_tc_free_string(outReport)
	return C.GoString(outBody), C.GoString(outReport), nil
}
