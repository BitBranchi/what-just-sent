const noticeOverlay = document.getElementById("notice-overlay");
const noticeClose = document.getElementById("notice-close");
const basicPara = document.getElementById("basic-para");
const queryContainer = document.getElementById("query-container");
const headerContainer = document.getElementById("header-container");

noticeClose.addEventListener("click", () => {
  noticeOverlay.classList.add("is-hidden");

  load().catch((error) => {
    console.error(error);
    basicPara.textContent = "Could not load your request. Try reloading the page.";
  });
});

// textContent treats everything as plain text, so visitors can't inject HTML.
function createText(tag, text, className) {
  const element = document.createElement(tag);
  element.textContent = text;
  if (className) element.className = className;
  return element;
}

function createRow(name, value, note) {
  const row = document.createElement("div");
  row.className = "row";
  row.append(createText("h3", name), createText("p", value, "value"));
  if (note) row.append(createText("p", note, "note"));
  return row;
}

async function load() {
  const response = await fetch("/api/inspect" + location.search);
  if (!response.ok) {
    throw new Error("Request failed: " + response.status);
  }

  const data = await response.json();
  basicPara.textContent = `Method: ${data.method} | Path: ${data.path}`;

  for (const pair of data.query) {
    queryContainer.append(createRow(pair.name, pair.value));
  }
  if (data.query.length === 0) {
    queryContainer.append(createText("p", "No query. Try adding ?color=purple to the address.", "note"));
  }

  for (const header of data.headers) {
    const value = header.hidden ? "[hidden]" : header.value;
    headerContainer.append(createRow(header.name, value, header.note));
  }
}
