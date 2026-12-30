import inspect
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest

import ccwkolib


AT = "2026-12-26T10:00:00Z"
LATER = "2026-12-26T11:00:00Z"
POLICY = json.dumps({
    "transitions": {"zone": {"default": ["zone-test", "agent-review"]}},
    "reporters": {"agent-review": ["adams"]},
})
RESULT = {
    "result_id": "z1", "name": "zone-test", "outcome": "pass",
    "revision": "r1", "scope": "lib", "at": AT, "actor": "dan",
    "evidence": ("first", "second", "first"),
}


class InstalledWheelParity(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.native = self.root / "native"
        self.oracle = self.root / "oracle"
        self.exe = os.environ["CCWKO_EXE"]
        self.assertTrue(os.path.isabs(self.exe))
        self.assertTrue(os.access(self.exe, os.X_OK))
        self.marker = self.root / "cli-fallback-invoked"
        bin_dir = self.root / "bin"
        bin_dir.mkdir()
        canary = bin_dir / "ccwko"
        canary.write_text("#!/bin/sh\nprintf invoked > " + shlex.quote(str(self.marker)) + "\nexit 99\n",
                          encoding="utf-8")
        canary.chmod(0o755)
        original_path = os.environ.get("PATH")
        original_exe = os.environ["CCWKO_EXE"]
        def restore_environment():
            os.environ["CCWKO_EXE"] = original_exe
            if original_path is None:
                os.environ.pop("PATH", None)
            else:
                os.environ["PATH"] = original_path
        self.addCleanup(restore_environment)
        self.addCleanup(lambda: self.assertFalse(self.marker.exists(), "binding invoked CLI fallback"))
        os.environ["CCWKO_EXE"] = str(canary)
        os.environ["PATH"] = str(bin_dir) + os.pathsep + (original_path or "")
        for store in (self.native, self.oracle):
            self.cli(store, "cut", "wo-1", "--group", "lib", "--goal", "deliver",
                     "--done-when", "verified", "--at", AT, "--actor", "dan")

    def cli(self, store, *args, code=0):
        argv = [self.exe, *args, "--json"]
        if store is not None:
            argv.extend(("--store", str(store)))
        result = subprocess.run(argv, cwd=self.root, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, code, (argv, result.stdout, result.stderr))
        return json.loads(result.stdout)

    def report_args(self, at=AT, actor="dan", evidence=()):
        args = ["--at", at, "--actor", actor]
        for item in evidence:
            args.extend(("--evidence", item))
        return args

    def result_args(self, result):
        args = ["result", "wo-1"]
        for key in ("result_id", "name", "outcome", "revision", "scope"):
            args.extend(("--" + key.replace("_", "-"), result[key]))
        args.extend(self.report_args(result["at"], result["actor"], result.get("evidence", ())))
        if result.get("supersedes") is not None:
            args.extend(("--supersedes", result["supersedes"]))
        return args

    def result_pair(self, result):
        expected = self.cli(self.oracle, *self.result_args(result))["record"]
        actual = ccwkolib.record_result(str(self.native), "wo-1", **result)
        self.assertEqual(actual, expected)
        self.assert_store_contents_equal()
        return actual

    def assert_store_contents_equal(self):
        def contents(store):
            return {str(path.relative_to(store)): path.read_bytes()
                    for path in store.rglob("*") if path.is_file()}
        self.assertEqual(contents(self.native), contents(self.oracle))

    def snapshot(self, store, *, ignore_directory_mtime=False):
        paths = [store, *store.rglob("*")] if store.exists() else []
        return {
            str(path.relative_to(store)): (
                path.stat().st_dev, path.stat().st_ino, path.stat().st_mode,
                None if ignore_directory_mtime and path.is_dir() else path.stat().st_mtime_ns,
                path.read_bytes() if path.is_file() else None,
            )
            for path in paths
        }

    def same_error(self, exception, code, command, native_call, *, store=True):
        before_native = self.snapshot(self.native)
        before_oracle = self.snapshot(self.oracle)
        response = self.cli(self.oracle if store else None, *command, code=code)
        with self.assertRaises(exception) as caught:
            native_call()
        error = caught.exception
        self.assertEqual(error.reason.replace(str(self.native), "<store>"),
                         response["reason"].replace(str(self.oracle), "<store>"))
        if code == 3:
            self.assertEqual(error.rule, response["rule"])
        if code == 5:
            self.assertEqual(error.kind, response["error"])
        self.assertEqual(self.snapshot(self.native), before_native)
        self.assertEqual(self.snapshot(self.oracle), before_oracle)
        return error

    def ready(self):
        for store in (self.native, self.oracle):
            for command, args in (
                ("join", ("--revision", "r1")),
                ("zone-test-pass", ("--revision", "r1")),
                ("push-verified", ("--pushed", "r1", "--remote", "r1")),
            ):
                self.cli(store, command, "wo-1", *args, *self.report_args())

    def evaluate_args(self, policy, results=None, revision_of=None, order=None):
        policy_path = self.root / "policy.json"
        policy_path.write_text(policy, encoding="utf-8")
        args = ["evaluate", "--transition", "zone", "--parent", "develop-1.0",
                "--scope", "lib", "--revision", "r1", "--policy", str(policy_path)]
        if results is not None:
            results_path = self.root / "results.json"
            results_path.write_text(results, encoding="utf-8")
            args.extend(("--results", str(results_path)))
        for name, revision in (revision_of or {}).items():
            args.extend(("--revision-of", name + "=" + revision))
        if order is not None:
            args.extend(("--order", order))
        return args

    def evaluate_native(self, policy=POLICY, results=None, revision_of=None, order=None):
        return ccwkolib.evaluate(
            transition="zone", parent="develop-1.0", scope="lib", revision="r1",
            policy_json=policy, results_json=results, revision_of=revision_of,
            order=order, store=str(self.native) if order is not None else None,
        )

    def test_record_result(self):
        first = self.result_pair(RESULT)
        self.assertEqual(first["results"], [{
            "id": "z1", "name": "zone-test", "outcome": "pass", "revision": "r1",
            "scope": "lib", "at": AT, "actor": "dan",
            "evidence": ["first", "second", "first"],
        }])
        second = {**RESULT, "result_id": "z2", "outcome": "fail", "at": LATER,
                  "supersedes": "z1", "evidence": ("proof",)}
        later = self.result_pair(second)
        self.assertEqual(later["results"][1], {
            "id": "z2", "name": "zone-test", "outcome": "fail", "revision": "r1",
            "scope": "lib", "at": LATER, "actor": "dan", "evidence": ["proof"],
            "supersedes": "z1",
        })
        native_before = self.snapshot(self.native)
        oracle_before = self.snapshot(self.oracle)
        self.assertEqual(ccwkolib.record_result(str(self.native), "wo-1", **RESULT), later)
        self.assertEqual(self.cli(self.oracle, *self.result_args(RESULT))["record"], later)
        self.assertEqual(self.snapshot(self.native), native_before)
        self.assertEqual(self.snapshot(self.oracle), oracle_before)
        conflict = {**RESULT, "evidence": ("first", "first", "second")}
        self.same_error(ccwkolib.RuleError, 3, self.result_args(conflict),
                        lambda: ccwkolib.record_result(str(self.native), "wo-1", **conflict))

    def test_record_result_write_io_error(self):
        native_script = """
import json, resource, signal, sys
import ccwkolib
signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
resource.setrlimit(resource.RLIMIT_FSIZE, (0, 0))
try:
    ccwkolib.record_result(sys.argv[1], 'wo-1', **json.loads(sys.argv[2]))
except ccwkolib.StoreError as error:
    print(json.dumps({'kind': error.kind, 'reason': error.reason}))
else:
    raise AssertionError('record_result unexpectedly wrote the record')
"""
        oracle_script = """
import os, resource, signal, sys
signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
resource.setrlimit(resource.RLIMIT_FSIZE, (0, 0))
os.execv(sys.argv[1], sys.argv[1:])
"""
        native_before = self.snapshot(self.native, ignore_directory_mtime=True)
        oracle_before = self.snapshot(self.oracle, ignore_directory_mtime=True)
        native = subprocess.run(
            [sys.executable, "-I", "-c", native_script, str(self.native), json.dumps(RESULT)],
            cwd=self.root, capture_output=True, text=True, check=False,
        )
        self.assertEqual(native.returncode, 0, (native.stdout, native.stderr))
        oracle = subprocess.run(
            [sys.executable, "-I", "-c", oracle_script, self.exe, *self.result_args(RESULT),
             "--store", str(self.oracle), "--json"],
            cwd=self.root, capture_output=True, text=True, check=False,
        )
        self.assertEqual(oracle.returncode, 5, (oracle.stdout, oracle.stderr))
        actual, expected = json.loads(native.stdout), json.loads(oracle.stdout)
        self.assertEqual(actual["kind"], "io")
        self.assertEqual(actual["kind"], expected["error"])
        self.assertEqual(actual["reason"], expected["reason"])
        self.assertEqual(self.snapshot(self.native, ignore_directory_mtime=True), native_before)
        self.assertEqual(self.snapshot(self.oracle, ignore_directory_mtime=True), oracle_before)
        self.assert_store_contents_equal()

    def test_open_orders(self):
        self.result_pair(RESULT)
        for store in (self.native, self.oracle):
            self.cli(store, "cut", "wo-2", "--group", "lib", "--goal", "deliver",
                     "--done-when", "verified", *self.report_args())
            self.cli(store, "need", "wo-1", "--path", "unexpected/file", *self.report_args())
            self.cli(store, "join", "wo-1", "--revision", "r1", *self.report_args())
        native_before, oracle_before = self.snapshot(self.native), self.snapshot(self.oracle)
        expected = self.cli(self.oracle, "list")["orders"]
        actual = ccwkolib.open_orders(str(self.native))
        self.assertEqual(actual, expected)
        self.assertEqual(len(actual), 2)
        first = next(entry for entry in actual if entry["record"]["id"] == "wo-1")
        self.assertIsNotNone(first["last_outcomes"]["join"])
        self.assertEqual(first["gaps"], ["unexpected/file"])
        self.assertEqual(first["record"]["results"][0]["id"], "z1")
        self.assertEqual(self.snapshot(self.native), native_before)
        self.assertEqual(self.snapshot(self.oracle), oracle_before)

    def test_evaluate(self):
        self.result_pair(RESULT)
        supplied = [{"id": "a1", "name": "agent-review", "outcome": "pass",
                     "revision": "r2", "scope": "lib", "at": AT, "actor": "adams",
                     "evidence": ["review"]}]
        cases = [
            ("storeless-empty", None, None, None, False),
            ("storeless-results", json.dumps(supplied), {"agent-review": "r2"}, None, False),
            ("stored-and-override", json.dumps(supplied), {"agent-review": "r2"}, "wo-1", True),
            ("stored-stale", json.dumps(supplied), None, "wo-1", False),
        ]
        for name, results, revisions, order, eligible in cases:
            with self.subTest(name=name):
                args = self.evaluate_args(POLICY, results, revisions, order)
                native_before, oracle_before = self.snapshot(self.native), self.snapshot(self.oracle)
                expected = self.cli(self.oracle if order else None, *args)
                del expected["ok"]
                actual = self.evaluate_native(results=results, revision_of=revisions, order=order)
                self.assertEqual(actual, expected)
                self.assertIs(actual["eligible"], eligible)
                self.assertNotIn("ok", actual)
                self.assertEqual("state" in actual, order is not None)
                self.assertEqual(self.snapshot(self.native), native_before)
                self.assertEqual(self.snapshot(self.oracle), oracle_before)
        duplicate = json.dumps([{**supplied[0], "id": "z1"}])
        for name, policy, results, order in (
            ("bad-policy-json", "{", None, None),
            ("duplicate-policy-key", '{"transitions":{},"transitions":{}}', None, None),
            ("unknown-policy-key", '{"unexpected": 1}', None, None),
            ("bad-results-json", POLICY, "[", None),
            ("duplicate-result-key", POLICY, '[{"id":"a","id":"b"}]', None),
            ("unknown-result-key", POLICY, json.dumps([{**supplied[0], "extra": 1}]), None),
            ("duplicate-id", POLICY, duplicate, "wo-1"),
        ):
            with self.subTest(name=name):
                args = self.evaluate_args(policy, results, order=order)
                self.same_error(ccwkolib.RuleError, 3, args,
                                lambda: self.evaluate_native(policy, results, order=order),
                                store=order is not None)

    def test_close(self):
        for name, kwargs, flags in (
            ("removed", {"removed": True}, ("--removed",)),
            ("kept", {"kept": ["one", "two"]}, ("--kept", "one", "--kept", "two")),
            ("failed", {"clean_failed": "busy"}, ("--clean-failed", "busy")),
        ):
            with self.subTest(name=name):
                with tempfile.TemporaryDirectory(dir=self.root) as directory:
                    old_native, old_oracle = self.native, self.oracle
                    self.native, self.oracle = Path(directory) / "native", Path(directory) / "oracle"
                    try:
                        for store in (self.native, self.oracle):
                            self.cli(store, "cut", "wo-1", "--group", "lib", "--goal", "deliver",
                                     "--done-when", "verified", *self.report_args())
                        self.ready()
                        args = ("close", "wo-1", *flags, *self.report_args(evidence=("proof",)))
                        expected = self.cli(self.oracle, *args)["record"]
                        actual = ccwkolib.close(str(self.native), "wo-1", at=AT, actor="dan",
                                                evidence=("proof",), **kwargs)
                        self.assertEqual(actual, expected)
                        self.assert_store_contents_equal()
                        before_native, before_oracle = self.snapshot(self.native), self.snapshot(self.oracle)
                        self.assertEqual(ccwkolib.close(str(self.native), "wo-1", at=LATER,
                                                        actor="dan", **kwargs), actual)
                        self.assertEqual(self.cli(self.oracle, "close", "wo-1", *flags,
                                                  *self.report_args(at=LATER))["record"], expected)
                        self.assertEqual(self.snapshot(self.native), before_native)
                        self.assertEqual(self.snapshot(self.oracle), before_oracle)
                    finally:
                        self.native, self.oracle = old_native, old_oracle

    def test_cleanup_pending(self):
        self.ready()
        self.cli(self.oracle, "close", "wo-1", "--clean-failed", "busy", *self.report_args())
        ccwkolib.close(str(self.native), "wo-1", at=AT, actor="dan", clean_failed="busy")
        before_native, before_oracle = self.snapshot(self.native), self.snapshot(self.oracle)
        self.assertEqual(ccwkolib.cleanup_pending(str(self.native)),
                         self.cli(self.oracle, "cleanup-pending")["pending"])
        self.assertEqual(ccwkolib.cleanup_pending(str(self.native)),
                         [{"id": "wo-1", "group": "lib", "error": "busy"}])
        self.assertEqual(self.snapshot(self.native), before_native)
        self.assertEqual(self.snapshot(self.oracle), before_oracle)
        for store in (self.native, self.oracle):
            (store / "torn.json").write_text("{", encoding="utf-8")
        self.same_error(ccwkolib.StoreError, 5, ("cleanup-pending",),
                        lambda: ccwkolib.cleanup_pending(str(self.native)))

    def test_cleanup_resolved(self):
        self.ready()
        self.cli(self.oracle, "close", "wo-1", "--clean-failed", "busy", *self.report_args())
        ccwkolib.close(str(self.native), "wo-1", at=AT, actor="dan", clean_failed="busy")
        args = ("cleanup-resolved", "wo-1", *self.report_args(at=LATER, evidence=("proof",)))
        expected = self.cli(self.oracle, *args)["record"]
        actual = ccwkolib.cleanup_resolved(str(self.native), "wo-1", at=LATER,
                                           actor="dan", evidence=("proof",))
        self.assertEqual(actual, expected)
        self.assert_store_contents_equal()
        before_native, before_oracle = self.snapshot(self.native), self.snapshot(self.oracle)
        self.assertEqual(ccwkolib.cleanup_resolved(str(self.native), "wo-1", at=LATER,
                                                   actor="dan", evidence=("proof",)), actual)
        self.assertEqual(self.cli(self.oracle, *args)["record"], expected)
        self.assertEqual(ccwkolib.cleanup_pending(str(self.native)), [])
        self.assertEqual(self.cli(self.oracle, "cleanup-pending")["pending"], [])
        self.assertEqual(self.snapshot(self.native), before_native)
        self.assertEqual(self.snapshot(self.oracle), before_oracle)

    def test_exception_contract_and_pre_io_validation(self):
        required = inspect.Parameter.empty
        positional = inspect.Parameter.POSITIONAL_OR_KEYWORD
        keyword = inspect.Parameter.KEYWORD_ONLY
        signatures = (
            (ccwkolib.open_orders, [("store", positional, required)]),
            (ccwkolib.record_result, [("store", positional, required), ("order", positional, required),
                *((name, keyword, required) for name in
                  ("result_id", "name", "outcome", "revision", "scope", "at", "actor")),
                ("evidence", keyword, ()), ("supersedes", keyword, None)]),
            (ccwkolib.evaluate, [*((name, keyword, required) for name in
                ("transition", "parent", "scope", "revision", "policy_json")),
                *((name, keyword, None) for name in ("revision_of", "results_json", "order", "store"))]),
            (ccwkolib.close, [("store", positional, required), ("order", positional, required),
                ("at", keyword, required), ("actor", keyword, required), ("removed", keyword, False),
                ("kept", keyword, None), ("clean_failed", keyword, None), ("evidence", keyword, ())]),
            (ccwkolib.cleanup_pending, [("store", positional, required)]),
            (ccwkolib.cleanup_resolved, [("store", positional, required), ("order", positional, required),
                ("at", keyword, required), ("actor", keyword, required), ("evidence", keyword, ())]),
        )
        for function, expected in signatures:
            with self.subTest(signature=function.__name__):
                parameters = inspect.signature(function).parameters.values()
                self.assertEqual([(p.name, p.kind, p.default) for p in parameters], expected)
        for cls, parent in ((ccwkolib.UsageError, ValueError), (ccwkolib.RuleError, ValueError),
                            (ccwkolib.NotFoundError, LookupError), (ccwkolib.StoreError, OSError)):
            with self.subTest(exception=cls.__name__):
                self.assertTrue(issubclass(cls, parent))
        missing = str(self.root / "missing-store")
        invalid = [
            (TypeError, lambda: ccwkolib.open_orders()),
            (TypeError, lambda: ccwkolib.open_orders(42)),
            (TypeError, lambda: ccwkolib.record_result(missing, "wo-1", **{**RESULT, "evidence": [1]})),
            (TypeError, lambda: ccwkolib.record_result(missing, "wo-1", **{**RESULT, "evidence": "proof"})),
            (TypeError, lambda: ccwkolib.evaluate(transition="zone")),
            (TypeError, lambda: ccwkolib.close(missing, "wo-1", at=AT, actor="dan", removed="yes")),
            (TypeError, lambda: ccwkolib.close(missing, "wo-1", at=AT, actor="dan", kept="one")),
            (ccwkolib.UsageError, lambda: ccwkolib.close(missing, "wo-1", at=AT, actor="dan")),
            (ccwkolib.UsageError, lambda: ccwkolib.close(missing, "wo-1", at=AT, actor="dan", removed=True, kept=["x"])),
            (ccwkolib.UsageError, lambda: ccwkolib.evaluate(transition="zone", parent="p", scope="lib", revision="r1", policy_json=POLICY, order="wo-1")),
            (ccwkolib.UsageError, lambda: ccwkolib.evaluate(transition="zone", parent="p", scope="lib", revision="r1", policy_json=POLICY, store=missing)),
        ]
        for exception, call in invalid:
            with self.subTest(exception=exception.__name__, call=call):
                before = self.snapshot(self.root)
                with self.assertRaises(exception) as caught:
                    call()
                if exception is ccwkolib.UsageError:
                    self.assertIsInstance(caught.exception.reason, str)
                self.assertEqual(self.snapshot(self.root), before)
                self.assertFalse(Path(missing).exists())
        self.same_error(ccwkolib.NotFoundError, 4, ("cleanup-resolved", "absent", *self.report_args()),
                        lambda: ccwkolib.cleanup_resolved(str(self.native), "absent", at=AT, actor="dan"))
        for store in (self.native, self.oracle):
            (store / "wo-1.json").write_text("{", encoding="utf-8")
        error = self.same_error(ccwkolib.StoreError, 5, ("cleanup-resolved", "wo-1", *self.report_args()),
                                lambda: ccwkolib.cleanup_resolved(str(self.native), "wo-1", at=AT, actor="dan"))
        self.assertEqual(error.kind, "torn")
        old_native, old_oracle = self.native, self.oracle
        self.native, self.oracle = self.root / "native-file", self.root / "oracle-file"
        try:
            self.native.write_text("not a store", encoding="utf-8")
            self.oracle.write_text("not a store", encoding="utf-8")
            error = self.same_error(ccwkolib.StoreError, 5, ("cleanup-pending",),
                                    lambda: ccwkolib.cleanup_pending(str(self.native)))
            self.assertEqual(error.kind, "access")
        finally:
            self.native, self.oracle = old_native, old_oracle

    def test_inert_installed_import_without_cli(self):
        script = """
import os, subprocess
os.environ.pop('CCWKO_EXE', None)
def forbidden(*args, **kwargs):
    raise AssertionError('subprocess invoked')
subprocess.Popen = forbidden
os.system = forbidden
import ccwkolib
assert ccwkolib.__version__ == '0.1.0'
result = ccwkolib.evaluate(transition='zone', parent='p', scope='lib', revision='r1', policy_json=POLICY)
assert result['eligible'] is False
assert 'state' not in result
""".replace("POLICY", repr(POLICY))
        env = os.environ.copy()
        env.pop("CCWKO_EXE", None)
        before = self.snapshot(self.root)
        result = subprocess.run([sys.executable, "-I", "-c", script], cwd=self.root,
                                env=env, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 0, (result.stdout, result.stderr))
        self.assertEqual(self.snapshot(self.root), before)


if __name__ == "__main__":
    unittest.main()
