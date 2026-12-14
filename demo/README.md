# GIL Revisit · local replay

From the checkout root, use Node 22 or newer and run

    npm ci --prefix mcp-app
    node --test demo/scenario.test.mjs ui/layout.test.mjs
    site=$(mktemp -d)
    node demo/build.mjs "$site"
    node demo/check-site.mjs "$site"

Open the generated index.html directly in a browser. Only this standalone file is needed. It embeds the shared Monitor renderer, styles, license and three PNGs. No server, model, integration, or access to local project records is needed. External links only open on request.

The English scenario is a condensed reconstruction of the recorded Night Waves rehearsal through C4. The three images are the starting file, the failed crop and the final layout from that rehearsal. Recovery reuses the starting bytes because the recorded restored file matched the original. This is a replay of that check, not a new restore or a new execution of Core. The build checks the PNG digests. No raw session or private project data belongs in this directory.

Check at desktop and phone widths. Replay the return arrow, visit the recovery and layout nodes, open both images, inspect the failed branch again, zoom and restart. With reduced motion the replay should switch immediately.

## Codex view

The left conversation, reply button and plan approval are scripted. The right panel embeds the shared Monitor UI with a local GIL_HOST. The evidence adapter provides in-memory image chunks to the MCP app's visual renderer. Neither a live Codex host nor an MCP server is involved.

Approve the plan on the right. After the crop fails, send the suggested Revisit reply on the left. Start a new Codex session after recovery. The replay clears chat while retaining the same 14-step Monitor graph. Send Continue. The two links open the C2/S3 and C3/S3 verification reports. Play the retry to add the new layout. This session switch is scripted and uses only the in-memory fixture. It does not launch Codex or restore a real session. Once the new layout passes, select the highlighted C2/S3 node or use the suggested action to open Evidence. Compare the preserved crop with C4/S3. Both reports remain on the 19-node graph. The header links to the repository, the recorded Codex session and installation instructions. On narrow screens use Monitor and Chat to switch views. The footer jumps to a checkpoint or restarts the replay.

## GitHub Pages

The workflow in [demo-pages.yml](../.github/workflows/demo-pages.yml) tests relevant pull requests. A merge alone does not publish anything. Only the generated index.html is uploaded for deployment. Keep generated output outside the checkout.

1. After review and merge, check for any existing site before selecting **Settings → Pages → Build and deployment → GitHub Actions**. The demo occupies the project site root.
2. Restrict the **github-pages** environment to the main branch. Keep any required reviewers in place.
3. From **Actions → GIL demo on GitHub Pages → Run workflow**, select **main**. Check the deployment URL reported by the job. The expected project path is `/gil/` under the default GitHub Pages domain.
4. Open the URL signed out and repeat the desktop and phone checks above. Confirm the GitHub link works before announcing the URL or adding it to the project README.

To revert, restore the last known good demo and its dependencies through a reviewed PR, then run the workflow again on main.
