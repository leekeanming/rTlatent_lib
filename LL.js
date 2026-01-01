import init, { query_similarity } from "./pkg/latent_lib.js";

let docs = []; // will store many files: [{name, text}, ...]

function readFileAsText(file) {
  return new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result || ""));
    r.onerror = reject;
    r.readAsText(file);
  });
}

async function main() {
  await init();

  const fileInput = document.getElementById("fileInput");
  const queryInput = document.getElementById("queryInput");
  const searchBtn = document.getElementById("searchBtn");
  const resultEl = document.getElementById("result");

  // ✅ load & keep multiple files (append, not replace)
  fileInput.addEventListener("change", async (e) => {
    const files = Array.from(e.target.files || []);
    if (!files.length) return;

    const newDocs = await Promise.all(
      files.map(async (f) => ({
        name: f.name,
        text: await readFileAsText(f),
      }))
    );

    // append to keep old ones
    docs.push(...newDocs);

    resultEl.textContent =
      `Loaded ${docs.length} file(s): ` + docs.map(d => d.name).join(", ");

    // OPTIONAL:
    // If you want to be able to select the SAME file again and trigger "change",
    // you can clear it. But then the UI shows "No file chosen".
    // fileInput.value = "";
  });

  searchBtn.addEventListener("click", () => {
    const query = queryInput.value.trim();

    if (!docs.length) {
      alert("Please upload .txt files first!");
      return;
    }
    if (!query) {
      alert("Enter a search query!");
      return;
    }

    // Score every file, sort desc
    const ranked = docs
      .map((d) => ({ name: d.name, score: query_similarity(d.text, query) }))
      .sort((a, b) => b.score - a.score);

    // Show all results
    resultEl.innerHTML = ranked
      .map((r, i) => `${i + 1}. ${r.name} — <b>${r.score.toFixed(3)}</b>`)
      .join("<br/>");
  });
}

main();
