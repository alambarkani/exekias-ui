// Run from the workspace root after building the web bindings.
import assert from "node:assert/strict";
import { readFile, mkdir } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(resolve("target/web-tools/package.json"))("playwright-core");
const html = (await readFile("gallery/index.html", "utf8"))
    .replace('<link data-trunk rel="rust">', "")
    .replace("</body>", '<script type="module">import init from "./gallery.js"; await init();</script></body>');
const files = new Map([
    ["/", ["text/html; charset=utf-8", html]],
    ["/gallery.js", ["text/javascript", await readFile("target/web-test/gallery.js")]],
    ["/gallery_bg.wasm", ["application/wasm", await readFile("target/web-test/gallery_bg.wasm")]],
]);
const server = createServer((request, response) => {
    if (request.url === "/favicon.ico") return response.writeHead(204).end();
    const asset = files.get(request.url);
    if (!asset) return response.writeHead(404).end();
    response.writeHead(200, { "Content-Type": asset[0] }).end(asset[1]);
});
await mkdir("target/screenshots", { recursive: true });
await new Promise(done => server.listen(0, "127.0.0.1", done));
let browser;
try {
    browser = await chromium.launch({ channel: process.env.BROWSER_CHANNEL || "msedge",
        args: ["--no-first-run"], headless: true });
    const page = await browser.newPage({ viewport: { width: 1280, height: 840 }, deviceScaleFactor: 1 });
    const errors = [];
    page.on("pageerror", error => { console.error(error); errors.push(error.message); });
    page.on("console", message => {
        if (message.type() === "error") console.error(message.text().slice(0, 600));
    });
    const waitForPage = async name => {
        await page.waitForFunction(expected => document.title === expected, name + " | Exekias UI", {timeout: 15000});
        console.log("Opened", name);
    };
    const snapshot = async name => {
        await page.mouse.move(1, 1);
        await page.waitForTimeout(400);
        const png = await page.screenshot({ path: "target/screenshots/" + name + ".png" });
        assert(png.length > 8000, "Empty canvas: " + name);
        if (["desktop", "narrow"].includes(name) && !process.argv.includes("--capture")) {
            const reference = await readFile("docs/snapshots/" + name + ".png");
            const mismatch = await page.evaluate(async ([expected, actual]) => {
                const decode = async url => {
                    const bitmap = await createImageBitmap(await (await fetch(url)).blob());
                    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
                    const ctx = canvas.getContext("2d");
                    ctx.drawImage(bitmap, 0, 0);
                    return ctx.getImageData(0, 0, bitmap.width, bitmap.height);
                };
                const a = await decode(expected), b = await decode(actual);
                if (a.width !== b.width || a.height !== b.height) return 1;
                let changed = 0;
                for (let i = 0; i < a.data.length; i += 4) {
                    for (let c = i; c < i + 3; c++) {
                        if (Math.abs(a.data[c] - b.data[c]) > 24) {
                            changed++;
                            break;
                        }
                    }
                }
                return changed / (a.width * a.height);
            }, [reference, png].map(buffer => "data:image/png;base64," + buffer.toString("base64")));
            console.log(name, (100 * mismatch).toFixed(3) + "% changed");
            assert(mismatch < 0.005, "Review " + name + " snapshot");
        }
        return png;
    };
    await page.goto("http://127.0.0.1:" + server.address().port);
    try {
        await waitForPage("Button");
        await snapshot("desktop");
        await page.mouse.click(76, 575);
        await waitForPage("Switch");
        await snapshot("switch");
        const checkedIndicator = () => page.screenshot({ clip: { x: 1034, y: 319, width: 36, height: 20 } });
        const before = await checkedIndicator();
        await page.mouse.click(556, 318);
        await snapshot("toggled");
        assert(!before.equals(await checkedIndicator()), "Preview did not update the inspector");
        await page.keyboard.press("Control+k");
        await page.waitForTimeout(250);
        await page.keyboard.type("Data Grid", { delay: 45 });
        await page.keyboard.press("Enter");
        await waitForPage("Data Grid");
        await snapshot("grid");
        await page.setViewportSize({ width: 420, height: 840 });
        const narrow = await snapshot("narrow");
        await page.mouse.click(34, 30);
        assert(!narrow.equals(await snapshot("menu")), "Menu did not open");
        assert.deepEqual(errors, []);
    } catch (error) {
        await page.screenshot({path:"target/screenshots/failure.png"});
        throw error;
    }
} finally {
    await browser?.close();
    server.close();
}
