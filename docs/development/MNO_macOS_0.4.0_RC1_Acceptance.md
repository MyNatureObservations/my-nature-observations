# macOS v0.4.0 RC1 package acceptance

**Status: manual package acceptance confirmed by the project owner.**

- Tested build commit: `8cbe8c0d94ce0f2535354972752cef72c3ad377e`.
- DMG: `My-Nature-Observations-0.4.0-macos-arm64-rc1-8cbe8c0.dmg`.
- SHA-256: `229486b36b642104ba7164194c8f429fbbb302596bd9ef0bcf8865e98d6bcfeb`.

The build commit identifies the tested binary. This acceptance record was added
after the build.

## Confirmed manual checks

- Upgrade from public v0.3.0 with existing data and module settings.
- Journal entry creation and unlinking from manual and imported eBird visits.
- Places and its photo gallery, and Macaulay Library links.
- Observation explorer drill-down and return.
- Keyboard focus in the packaged app.
- Backup → Restore and Export → Open Import in separate disposable targets,
  including checks after restart.

## Automated and artifact evidence

The [public CI run for the base commit](https://github.com/MyNatureObservations/my-nature-observations/actions/runs/46313401775)
and candidate Svelte check are separate from manual package acceptance. DMG
integrity, signature, embedded MIT license, and bundled notices were checked
during packaging. The existing DMG and manifest were verified again when
recording acceptance.

## Reproduction checklist

Use the exact candidate DMG and its
SHA-256 manifest. Use separate disposable macOS accounts and synthetic data.
Launch the production app normally so it uses the account's normal journal path.

1. In a source test account, install [public v0.3.0](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.3.0).
   Create a journal entry with a captioned photo, a manual visit with a
   photo at a saved place, and an imported eBird visit with media and a
   journal link. Turn eBird import off while leaving Bird Observations on.
   Make a backup, upgrade using the candidate, then restart. Verify the
   content, links and both module choices survived.
2. Create and reopen a linked journal entry from each visit type, including
   the imported visit with eBird import off. Unlink from the journal on
   one visit and from the observation on the other. Verify the link change
   from both sides and confirm the visit and prose survive a restart.
3. Open Places from the top bar and via Show on map. Select a place and
   open its gallery. Check captions and a parent link. Open one and then
   multiple Macaulay references and check the browser destinations.
   In the explorer, open a period and its visits, then return and verify
   the question and filters survived. Check that the life list explains
   scientific-name grouping and eBird reporting forms.
4. In narrow and regular windows, use Tab and Shift+Tab in the journal,
   manual and eBird details, Places, the gallery and viewer, and the explorer.
   Check visible rounded focus at scroll edges. Close Places and the
   viewer with Escape, then return from an explorer result. Verify focus
   returns to the opener or originating result.
5. Produce a Backup and an Export from the candidate. In a separate
   disposable Restore account, select a readable copy of the backup and
   verify after restart. In another disposable Import account, use Open
   Import and verify after restart. In both, confirm that journal text,
   photos and captions, manual and imported visits, and links survived.
   Verify that replacement preserved the target account's module choices.

The prior DEV evidence and public CI are separate from acceptance of the
finished package. See the [release notes](MNO_macOS_0.4.0_Release_Notes.md).

## Public-download installation

The project owner confirmed that the app installed from the
[public macOS v0.4.0 prerelease](https://github.com/MyNatureObservations/my-nature-observations/releases/tag/v0.4.0)
worked after restart and preserved the existing journal content and module
settings. This check took place after publication, separately from RC1
package acceptance.

The public tag resolves to the [tested build commit](https://github.com/MyNatureObservations/my-nature-observations/commit/8cbe8c0d94ce0f2535354972752cef72c3ad377e).
At publication, both public assets were downloaded. The manifest named
`My-Nature-Observations-0.4.0-macos-arm64.dmg`, and the DMG matched the verified
SHA-256 `229486b36b642104ba7164194c8f429fbbb302596bd9ef0bcf8865e98d6bcfeb`.
