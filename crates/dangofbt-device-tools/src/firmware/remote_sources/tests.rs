use serde_json::json;

use super::*;

fn repo() -> Repo {
    Repo {
        owner: "org".into(),
        name: "project".into(),
    }
}

#[test]
fn application_release_selection_excludes_old_draft_and_non_firmware_assets() {
    let release = |id, tag, draft, name| {
        json!({
            "id":id, "tag_name":tag, "draft":draft, "html_url":"https://github.com/org/project",
            "assets":[{"name":name,"size":12,"browser_download_url":"https://github.com/file"}]
        })
    };
    let releases = json!([
        release(1, "260526", false, "tracker.uf2"),
        release(2, "260527", false, "tracker.hex"),
        release(3, "260528", true, "tracker.uf2"),
        release(4, "260529", false, "notes.txt"),
        release(5, "260530-beta", false, "app.zip"),
    ]);
    let versions = versions(&repo(), SourceChannel::Release, |url| {
        assert!(url.starts_with("https://api.github.com/repos/org/project/releases?"));
        Ok(serde_json::to_vec(&releases).unwrap())
    })
    .unwrap();
    assert_eq!(versions.iter().map(Version::id).collect::<Vec<_>>(), [5, 2]);
}

#[test]
fn dangofbt_release_assets_select_exact_radio_or_wired_destinations() {
    let catalog = BoardCatalog::load().unwrap();
    let assets = [
        "dangofbt-receiver-holyiot_21017.hex",
        "dangofbt-receiver-sk_cheesecake_recv33-261230.uf2",
        "dangofbt-tracker-sk_cheesecake_p10.uf2",
    ]
    .map(|name| {
        json!({"name":name, "size":512, "browser_download_url":format!("https://github.com/org/project/releases/download/261230/{name}")})
    });
    let releases = json!([{
        "id": 42, "tag_name":"261230", "html_url":"https://github.com/org/project",
        "assets": assets
    }]);
    let versions = versions(&repo(), SourceChannel::Release, |_| {
        Ok(serde_json::to_vec(&releases).unwrap())
    })
    .unwrap();
    let files = artifacts(&repo(), &versions[0], |_| {
        Ok(serde_json::to_vec(&assets).unwrap())
    })
    .unwrap();
    let selected: Vec<_> = files
        .iter()
        .flat_map(|file| catalog.matching_board_targets(file.name(), file.kind()))
        .collect();
    assert_eq!(
        selected,
        [
            "holyiot-21017",
            "dangofbt_sk_cheesecake_recv33/nrf52833/uf2",
            "dangofbt_sk_cheesecake_p10/nrf52840/uf2",
        ]
    );
}

#[test]
fn bootloader_release_selects_only_no_softdevice_updaters() {
    let updater = "update-board_bootloader-0.11.1-slimenrf_nosd.uf2";
    let assets = [
        updater,
        "board.hex",
        "update-board_bootloader-0.11.1_s140.uf2",
        "raw.uf2",
    ]
    .map(|name| {
        json!({
            "name":name,"size":12,"browser_download_url":"https://github.com/file"
        })
    });
    let releases = json!([{"id":42,"tag_name":"0.11.1","html_url":"https://github.com/org/project", "assets": assets}]);
    let versions = versions(&repo(), SourceChannel::BootloaderRelease, |_| {
        Ok(serde_json::to_vec(&releases).unwrap())
    })
    .unwrap();
    let files = artifacts(&repo(), &versions[0], |url| {
        assert!(url.contains("/releases/42/assets?"));
        Ok(serde_json::to_vec(&assets).unwrap())
    })
    .unwrap();
    assert_eq!(
        files.iter().map(Artifact::name).collect::<Vec<_>>(),
        [updater]
    );
}

#[test]
fn ci_policy_filters_branch_workflow_event_and_build_before_listing_metadata() {
    for (channel, branch, workflow, number) in [
        (
            SourceChannel::TrackerCi,
            "dev",
            ".github/workflows/workflow.yml",
            191,
        ),
        (
            SourceChannel::ReceiverCi,
            "dev",
            ".github/workflows/workflow.yml",
            68,
        ),
        (
            SourceChannel::BootloaderCi,
            "master",
            ".github/workflows/githubci.yml",
            1,
        ),
    ] {
        let run = json!({"id":10,"run_number":number,"head_branch":branch,"event":"push","status":"completed","conclusion":"success","path":workflow,"head_sha":"abc","html_url":"https://github.com/org/project","display_title":"build","created_at":"2026-10-25"});
        let mut runs = vec![run.clone()];
        for (key, value) in [
            ("head_branch", json!("other")),
            ("event", json!("pull_request")),
            ("path", json!("other")),
            ("conclusion", json!("failure")),
        ] {
            let mut rejected = run.clone();
            rejected["id"] = json!(runs.len());
            rejected[key] = value;
            runs.push(rejected);
        }
        if channel != SourceChannel::BootloaderCi {
            let mut old = run;
            old["id"] = json!(9);
            old["run_number"] = json!(number - 1);
            runs.push(old);
        }
        let versions = versions(&repo(), channel, |url| {
            assert!(url.contains(&format!("/actions/runs?branch={branch}&event=")));
            Ok(serde_json::to_vec(&json!({"workflow_runs": runs})).unwrap())
        })
        .unwrap();
        assert_eq!(versions.iter().map(Version::id).collect::<Vec<_>>(), [10]);
        let files = artifacts(&repo(), &versions[0], |url| {
            assert!(url.starts_with(
                "https://api.github.com/repos/org/project/actions/runs/10/artifacts?"
            ));
            Ok(serde_json::to_vec(&json!({"artifacts":[
                {"id":11,"name":"bundle #1","size_in_bytes":100,"expired":false},
                {"id":12,"name":"expired","size_in_bytes":200,"expired":true},
                {"id":13,"name":"receiver","size_in_bytes":200,"expired":false},
                {"id":14,"name":"oversize","size_in_bytes":33554433,"expired":false}
            ]}))
            .unwrap())
        })
        .unwrap();
        assert_eq!(
            files.len(),
            if channel == SourceChannel::TrackerCi {
                1
            } else {
                2
            }
        );
        assert_eq!(
            files[0].url(),
            "https://nightly.link/org/project/actions/runs/10/bundle%20%231.zip"
        );
    }
}
