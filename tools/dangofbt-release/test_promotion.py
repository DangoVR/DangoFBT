import base64
import hashlib
import hmac
from io import BytesIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

from promotion import approval_payload, promote


URL = "https://example.org/promote"
ORIGIN = "https://example.org/updates"
OWNER = "actions-15-3"
ENV = {
    "GITHUB_REPOSITORY": "DangoVR/DangoFBT", "DANGOFBT_PROMOTION_SECRET": "test secret",
    "DANGOFBT_PROMOTION_URL": URL, "UPDATES_ORIGIN": ORIGIN,
}


def response(data=b"", status=200):
    stream = BytesIO(data)
    stream.status = status
    return stream


class PromotionTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.bundle = Path(tmp.name)
        self.manifest = json.dumps({
            "version": "27.1.1", "build": 36, "commitSha": "c" * 40,
            "releasePage": "https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.1",
        }).encode()
        (self.bundle / "latest.json").write_bytes(self.manifest)
        (self.bundle / "latest.json.sig").write_bytes(b"signed\n")
        self.ack = {"owner": OWNER, "tag": "v27.1.1", "status": "success"}

    @patch("promotion.build_opener")
    def test_rejects_wrong_target_or_unsafe_config_before_post(self, opener):
        for change in ({"GITHUB_REPOSITORY": "other/DangoFBT"}, {"DANGOFBT_PROMOTION_SECRET": ""},
                       {"DANGOFBT_PROMOTION_URL": "http://example.org/promote"},
                       {"DANGOFBT_PROMOTION_URL": "https://user@example.org/promote"},
                       {"UPDATES_ORIGIN": "http://example.org"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                promote(self.bundle, OWNER, ["stable"], ENV | change)
        for channels in (["beta"], ["stable", "nightly"], ["stable", "beta", "nightly"]):
            with self.assertRaises(ValueError):
                promote(self.bundle, OWNER, channels, ENV)
        opener.assert_not_called()

    def preview(self):
        identity = {"id": "dev.dangovr.dangofbt", "version": "27.1.1-main.37",
                    "build": 37, "commitSha": "a" * 40}
        root = ORIGIN + "/releases/v27.1.1-main.37"
        self.manifest = json.dumps(identity | {
            "platforms": {"android": {"url": root + "/client.apk"}},
            "releasePage": root + "/index.html",
        }).encode()
        self.ack["tag"] = "v27.1.1-main.37"
        (self.bundle / "metadata.json").write_text(json.dumps(identity, indent=2) + "\n")
        (self.bundle / "latest.json").write_bytes(self.manifest)
        (self.bundle / "client.apk").write_bytes(b"installer")
        (self.bundle / "SHA256SUMS.txt").write_text("".join(
            f"{hashlib.sha256((self.bundle / name).read_bytes()).hexdigest()}  {name}\n"
            for name in ("latest.json", "latest.json.sig", "client.apk")
        ))

    @patch("promotion.current_main_run", return_value="700")
    @patch("promotion.build_opener")
    def test_preview_upload_binds_the_approved_archive_to_the_checked_main_push(self, opener, current):
        self.preview()
        staged = {}

        def serve(request, timeout):
            if request.full_url == URL:
                event = request.get_header("X-github-event")
                if event == "dangofbt-stage":
                    body = base64.b64decode(request.get_header("X-dangofbt-stage"))
                    staged.update(json.loads(body))
                    self.assertIs(staged.pop("stage"), True)
                    self.assertEqual(staged["ciRunId"], "700")
                    self.assertEqual(staged["commitSha"], "a" * 40)
                    payload = request.data.read()
                    self.assertEqual(int(request.get_header("Content-length")), len(payload))
                    self.assertEqual(staged["archiveSha256"], hashlib.sha256(payload).hexdigest())
                    with zipfile.ZipFile(BytesIO(payload)) as archive:
                        self.assertEqual({k: archive.read(k) for k in archive.namelist()},
                                         {p.name: p.read_bytes() for p in self.bundle.iterdir()})
                    status = 201
                else:
                    self.assertEqual(event, "dangofbt-promote")
                    body = request.data
                    self.assertEqual(json.loads(body), staged)
                    status = 202
                self.assertEqual(request.get_header("X-hub-signature-256"),
                                 "sha256=" + hmac.digest(b"test secret", body, "sha256").hex())
                return response(status=status)
            if request.full_url == URL + "?owner=actions-15-3&tag=v27.1.1-main.37":
                return response(json.dumps(self.ack).encode())
            self.assertIn(request.full_url, {ORIGIN + "/nightly/latest.json", ORIGIN + "/nightly/latest.json.sig"})
            return response(self.manifest if request.full_url.endswith(".json") else b"signed\n")

        opener.return_value.open.side_effect = serve
        promote(self.bundle, OWNER, ["nightly"], ENV | {"OWNER_RUN_ID": "15"})
        self.assertEqual(staged["owner"], OWNER)

    @patch("promotion.build_opener")
    @patch("promotion.current_main_run")
    def test_failed_upload_or_superseded_main_never_sends_promotion(self, current, opener):
        self.preview()
        for stage_status in (202, 201):
            with self.subTest(stage_status=stage_status):
                send = opener.return_value.open
                send.reset_mock()
                send.return_value = response(status=stage_status)
                current.side_effect = ["700", ValueError("superseded")]
                with self.assertRaisesRegex(ValueError, "staged preview|superseded"):
                    promote(self.bundle, OWNER, ["nightly"], ENV | {"OWNER_RUN_ID": "15"})
                self.assertEqual([call.args[0].get_header("X-github-event") for call in send.call_args_list],
                                 ["dangofbt-stage"])

    @patch("promotion.time.sleep", return_value=None)
    @patch("promotion.build_opener")
    def test_stable_waits_for_ack_and_last_signature_on_all_advancing_feeds(self, opener, sleep):
        requests = []
        acknowledgements = iter(["pending", "success", "success"])
        signatures = iter([b"old", b"signed\n"])

        def serve(request, timeout):
            requests.append(request)
            if request.full_url == URL:
                return response(status=202)
            if request.full_url == URL + "?owner=actions-15-3&tag=v27.1.1":
                return response(json.dumps(self.ack | {"status": next(acknowledgements)}).encode())
            if request.full_url == ORIGIN + "/beta/latest.json.sig":
                return response(next(signatures))
            return response(self.manifest if request.full_url.endswith(".json") else b"signed\n")

        opener.return_value.open.side_effect = serve
        promote(self.bundle, OWNER, ["stable", "beta"], ENV | {"EMBEDDED_PUBLIC_KEY": ""})
        post, = [r for r in requests if r.get_method() == "POST"]
        self.assertEqual(json.loads(post.data), {
            "repository": {"full_name": "DangoVR/DangoFBT"}, "tag": "v27.1.1", "channel": "stable",
            "build": 36, "commitSha": "c" * 40, "signature": "signed", "owner": OWNER,
        })
        self.assertEqual(post.get_header("X-github-event"), "dangofbt-promote")
        self.assertEqual(post.get_header("X-hub-signature-256"),
                         "sha256=" + hmac.new(b"test secret", post.data, "sha256").hexdigest())
        urls = [r.full_url for r in requests]
        for channel in ("stable", "beta"):
            for name in ("latest.json", "latest.json.sig"):
                self.assertIn(f"{ORIGIN}/{channel}/{name}", urls)
        self.assertEqual(urls.count(ORIGIN + "/beta/latest.json.sig"), 2)
        self.assertFalse(any("/nightly/" in url for url in urls))

    @patch("promotion.build_opener")
    def test_hmac_covers_approved_successor_key(self, opener):
        send = opener.return_value.open
        send.side_effect = [response(status=202), response(json.dumps(self.ack).encode()),
                            response(self.manifest), response(b"signed\n")]
        promote(self.bundle, OWNER, ["stable"], ENV | {"EMBEDDED_PUBLIC_KEY": "successor"})
        post = send.call_args_list[0].args[0]
        self.assertEqual(json.loads(post.data)["embeddedPublicKey"], "successor")
        self.assertEqual(post.get_header("X-hub-signature-256"),
                         "sha256=" + hmac.new(b"test secret", post.data, "sha256").hexdigest())

    @patch("promotion.build_opener")
    def test_rejected_queue_and_timeout_are_not_success(self, opener):
        send = opener.return_value.open
        send.side_effect = [response(status=200)]
        with self.assertRaises(ValueError):
            promote(self.bundle, OWNER, ["stable"], ENV)
        send.side_effect = [response(status=202)]
        with self.assertRaises(TimeoutError):
            promote(self.bundle, OWNER, ["stable"], ENV, timeout=0)

    @patch("promotion.build_opener")
    def test_promotion_errors_identify_the_expected_request_without_echoing_the_response(self, opener):
        send = opener.return_value.open
        secret = ENV["DANGOFBT_PROMOTION_SECRET"]
        for ack, message in (
            (self.ack | {"status": "failure"}, r"Promotion failed.*last-status\.json or service logs"),
            (self.ack | {"owner": secret, "status": "failure"}, "mismatched owner or tag"),
            (self.ack | {"tag": secret}, "mismatched owner or tag"),
            (self.ack | {"status": secret}, "Unexpected or missing promotion status"),
            ({"owner": OWNER, "tag": self.ack["tag"]}, "Unexpected or missing promotion status"),
        ):
            with self.subTest(ack=ack):
                send.side_effect = [response(status=202), response(json.dumps(ack | {"detail": secret}).encode())]
                with self.assertRaisesRegex(ValueError, message) as raised:
                    promote(self.bundle, OWNER, ["stable"], ENV)
                error = str(raised.exception)
                self.assertIn(OWNER, error)
                self.assertIn(self.ack["tag"], error)
                self.assertNotIn(secret, error)

    @patch("promotion.current_main_run", return_value="888")
    @patch("promotion.build_opener")
    def test_fast_ota_nightly_promotion_uses_effective_ota_tag_build_and_commit(self, opener, current):
        shell_ver = "27.1.1-main.35"
        ota_ver = "27.1.1-main.39"
        shell_sha = "a" * 40
        ota_sha = "b" * 40
        ota_root = f"{ORIGIN}/releases/v{ota_ver}"
        shell_root = f"{ORIGIN}/releases/v{shell_ver}"
        ota_pkg_bytes = b"ota-package-bytes"
        manifest_obj = {
            "id": "dev.dangovr.dangofbt",
            "version": shell_ver,
            "build": 35,
            "commitSha": shell_sha,
            "packageCommitSha": ota_sha,
            "releasePage": f"{ota_root}/index.html",
            "platforms": {
                "windows-x86_64": {
                    "url": f"{shell_root}/DangoFBT-{shell_ver}-windows-x86_64.zip",
                    "sha256": "1" * 64,
                    "size": 100,
                }
            },
            "package": {
                "version": ota_ver,
                "build": 39,
                "url": f"{ota_root}/DangoFBT-{ota_ver}.nshpkg",
                "sha256": hashlib.sha256(ota_pkg_bytes).hexdigest(),
                "size": len(ota_pkg_bytes),
                "minRuntime": "0.11.0",
            },
        }
        self.manifest = json.dumps(manifest_obj).encode()
        meta = {
            "id": "dev.dangovr.dangofbt",
            "version": ota_ver,
            "build": 39,
            "commitSha": ota_sha,
        }
        (self.bundle / "metadata.json").write_text(json.dumps(meta, indent=2) + "\n")
        (self.bundle / "latest.json").write_bytes(self.manifest)
        pkg_name = f"DangoFBT-{ota_ver}.nshpkg"
        (self.bundle / pkg_name).write_bytes(ota_pkg_bytes)
        (self.bundle / "SHA256SUMS.txt").write_text("".join(
            f"{hashlib.sha256((self.bundle / name).read_bytes()).hexdigest()}  {name}\n"
            for name in ("latest.json", "latest.json.sig", pkg_name)
        ))

        self.assertEqual(
            approval_payload(manifest_obj, OWNER, "signed", origin=ORIGIN),
            {
                "repository": {"full_name": "DangoVR/DangoFBT"},
                "tag": f"v{ota_ver}",
                "channel": "nightly",
                "build": 39,
                "commitSha": ota_sha,
                "owner": OWNER,
                "signature": "signed",
            },
        )
        # Stale Shell releasePage MUST fail approval_payload.
        with self.assertRaises(ValueError):
            approval_payload(
                manifest_obj | {"releasePage": f"{shell_root}/index.html"},
                OWNER, "signed", origin=ORIGIN,
            )

        staged = {}

        def serve(request, timeout):
            if request.full_url == URL:
                event = request.get_header("X-github-event")
                if event == "dangofbt-stage":
                    body = base64.b64decode(request.get_header("X-dangofbt-stage"))
                    staged.update(json.loads(body))
                    self.assertIs(staged.pop("stage"), True)
                    self.assertEqual(staged["tag"], f"v{ota_ver}")
                    self.assertEqual(staged["build"], 39)
                    self.assertEqual(staged["commitSha"], ota_sha)
                    self.assertEqual(staged["ciRunId"], "888")
                    payload = request.data.read()
                    self.assertEqual(staged["archiveSha256"], hashlib.sha256(payload).hexdigest())
                    return response(status=201)
                self.assertEqual(event, "dangofbt-promote")
                self.assertEqual(json.loads(request.data), staged)
                return response(status=202)
            if request.full_url == f"{URL}?owner={OWNER}&tag=v{ota_ver}":
                return response(json.dumps({"owner": OWNER, "tag": f"v{ota_ver}", "status": "success"}).encode())
            self.assertIn(request.full_url, {ORIGIN + "/nightly/latest.json", ORIGIN + "/nightly/latest.json.sig"})
            return response(self.manifest if request.full_url.endswith(".json") else b"signed\n")

        opener.return_value.open.side_effect = serve
        promote(self.bundle, OWNER, ["nightly"], ENV | {"OWNER_RUN_ID": "15"})
        current.assert_called_with(manifest_obj, "15")
