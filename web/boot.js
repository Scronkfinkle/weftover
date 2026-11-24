import init from "./weftover.js";
init().catch((e) => {
  // The runner throws to unwind once it has started.
  if (!String(e).includes("exceptions for control flow")) {
    document.getElementById("loading").textContent =
      "Weftover could not start: " + e;
    console.error(e);
  }
});
