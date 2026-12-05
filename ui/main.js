const form = document.querySelector("#inspect-form");
const text = document.querySelector("#text");
const submit = document.querySelector("#submit");
const resultPanel = document.querySelector(".result");
const status = document.querySelector("#status");
const bytes = document.querySelector("#bytes");
const scalars = document.querySelector("#scalars");
const lines = document.querySelector("#lines");
const host = document.querySelector("#host");
const invoke = window.__TAURI__?.core?.invoke;

if (!invoke) {
  submit.disabled = true;
  status.textContent = "Za izvedbo analize odpri aplikacijo iz Tauri.";
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!invoke || submit.disabled) return;

  submit.disabled = true;
  resultPanel.setAttribute("aria-busy", "true");
  status.textContent = "";
  status.classList.remove("error");

  try {
    const result = await invoke("inspect_text", { text: text.value });
    bytes.textContent = result.bytes;
    scalars.textContent = result.scalarValues;
    lines.textContent = result.lines;
    host.textContent = `${result.os} / ${result.architecture} · PID ${result.processId}`;
    status.textContent = "Analiza zaključena.";
  } catch (error) {
    for (const metric of [bytes, scalars, lines]) metric.textContent = "—";
    host.textContent = "Nativni proces se prikaže po analizi.";
    status.classList.add("error");
    status.textContent = typeof error === "string" ? error : "Analiza ni uspela.";
  } finally {
    resultPanel.setAttribute("aria-busy", "false");
    submit.disabled = false;
  }
});
