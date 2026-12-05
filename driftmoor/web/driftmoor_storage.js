// Driftmoor's character saves in the browser: a tiny miniquad plugin that gives the
// game (src/save.rs, web build) access to localStorage. Load after mq_js_bundle.js.
(function () {
    "use strict";
    var encoder = new TextEncoder();
    var decoder = new TextDecoder();

    function str(ptr, len) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }
    function copyOut(bytes, out) {
        new Uint8Array(wasm_memory.buffer, out, bytes.length).set(bytes);
    }
    // localStorage can be missing or throw (private mode, blocked third-party storage).
    function storage() {
        try {
            return window.localStorage;
        } catch (e) {
            return null;
        }
    }
    function getBytes(key) {
        var ls = storage();
        if (!ls) return null;
        try {
            var v = ls.getItem(key);
            return v === null ? null : encoder.encode(v);
        } catch (e) {
            return null;
        }
    }
    function keysBytes(prefix) {
        var ls = storage();
        if (!ls) return encoder.encode("");
        var keys = [];
        try {
            for (var i = 0; i < ls.length; i++) {
                var k = ls.key(i);
                if (k !== null && k.indexOf(prefix) === 0) keys.push(k);
            }
        } catch (e) {}
        return encoder.encode(keys.join("\n"));
    }

    function register_plugin(importObject) {
        var env = importObject.env;
        env.dm_storage_get_len = function (kp, kl) {
            var b = getBytes(str(kp, kl));
            return b === null ? -1 : b.length;
        };
        env.dm_storage_get = function (kp, kl, out) {
            var b = getBytes(str(kp, kl));
            if (b !== null) copyOut(b, out);
        };
        env.dm_storage_set = function (kp, kl, vp, vl) {
            var ls = storage();
            if (!ls) return 0;
            try {
                ls.setItem(str(kp, kl), str(vp, vl));
                return 1;
            } catch (e) {
                console.error("Driftmoor: could not save", e);
                return 0;
            }
        };
        env.dm_storage_remove = function (kp, kl) {
            var ls = storage();
            if (!ls) return;
            try {
                ls.removeItem(str(kp, kl));
            } catch (e) {}
        };
        env.dm_storage_keys_len = function (pp, pl) {
            return keysBytes(str(pp, pl)).length;
        };
        env.dm_storage_keys = function (pp, pl, out) {
            copyOut(keysBytes(str(pp, pl)), out);
        };
        // Screenshots (F8): hand the PNG to the browser as a download.
        env.dm_download = function (np, nl, dp, dl) {
            try {
                var bytes = new Uint8Array(wasm_memory.buffer, dp, dl).slice();
                var url = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
                var a = document.createElement("a");
                a.href = url;
                a.download = str(np, nl);
                document.body.appendChild(a);
                a.click();
                a.remove();
                setTimeout(function () { URL.revokeObjectURL(url); }, 10000);
            } catch (e) {
                console.error("Driftmoor: could not download the screenshot", e);
            }
        };
    }

    miniquad_add_plugin({ register_plugin: register_plugin, version: 1, name: "driftmoor_storage" });
})();
