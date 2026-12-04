"use strict";

(async function init() {
  const get = id => document.getElementById(id);
  const article = get("article"), nav = get("nav"), search = get("search");
  const results = get("results"), status = get("status"), pager = get("pager");
  const make = (tag, text) => Object.assign(document.createElement(tag), {textContent: text});
  const idx = {id:"index", title:"Chapter index"};
  const labs = {id:"labs", title:"Python and Rust labs", path:"labs/README.md"};
  let book;
  try {
    const response = await fetch("book.json");
    if (!response.ok) throw Error("HTTP " + response.status);
    book = await response.json();
  } catch (error) {
    article.textContent = "Unable to load the chapter catalog: " + error.message;
    return;
  }
  const chapters = book.parts.flatMap(p => p.sections.flatMap(s => s.chapters));
  const entries = [idx, labs, ...chapters, ...book.modules];
  const notes = entries.filter(e => e.path);
  const cache = new Map(), navLinks = new Map();
  let pageGeneration = 0, searchGeneration = 0;
  const label = e => e === labs ? e.title : e.number ? `${e.number} · ${e.title}` : e.path ? `${e.id} · ${e.title}` : e.title;
  function link(e, text = label(e)) {
    const a = make("a", text);
    a.href = "#" + e.id;
    return a;
  }
  function external(url, text) {
    const a = make("a", text);
    a.href = url;
    return a;
  }
  function createGroup(parent, label) {
    const details = document.createElement("details");
    details.append(make("summary", label));
    parent.append(details);
    return details;
  }
  function addNav(parent, e) {
    const a = link(e);
    if (e.number && !e.path) a.append(make("small", "Source only"));
    navLinks.set(e.id, a);
    parent.append(a);
  }
  addNav(nav, idx);
  addNav(nav, labs);
  for (const part of book.parts) {
    const parent = createGroup(nav, part.title);
    for (const section of part.sections) {
      const child = createGroup(parent, section.title);
      section.chapters.forEach(e => addNav(child, e));
    }
  }
  const modules = createGroup(nav, "Original topic modules");
  book.modules.slice(0,9).forEach(e => addNav(modules, e));
  const bonus = createGroup(nav, "Historical bonuses");
  book.modules.slice(9).forEach(e => addNav(bonus, e));

  function load(e) {
    if (!cache.has(e.id)) {
      cache.set(e.id, fetch(e.path).then(r => {
        if (!r.ok) throw Error("HTTP " + r.status);
        return r.text();
      }).catch(error => { cache.delete(e.id); throw error; }));
    }
    return cache.get(e.id);
  }
  function showIndex() {
    const available = chapters.filter(e => e.path);
    const intro = make("p", `${available.length} of ${chapters.length} chapter notes published. Every chapter has a link to the historical reading. The 15 earlier topic and bonus modules are still available in the sidebar.`);
    article.replaceChildren(make("h1", idx.title), intro, make("h2", "Start with the case studies"));
    const ready = make("ul", "");
    const selected = ["ch-08","ch-15","ch-19","ch-37","ch-40"];
    available.filter(e => selected.includes(e.id)).forEach(e => {
      const li = make("li", "");
      li.append(link(e));
      ready.append(li);
    });
    const lab = make("p", "Run the companion models in either language: ");
    lab.append(link(labs));
    article.append(ready, lab);
    for (const part of book.parts) {
      article.append(make("h2", part.title));
      for (const section of part.sections) {
        const list = make("ul", "");
        list.className = "index-list";
        for (const e of section.chapters) {
          const li = make("li", "");
          li.append(link(e), make("span", `  ·  p. ${e.page}  ·  ${e.path ? "Study note" : "Source only"}`));
          list.append(li);
        }
        article.append(make("h3", section.title), list);
      }
    }
  }
  function addOutline() {
    const headings = [...article.querySelectorAll("h2")];
    if (headings.length < 2) return;
    const outline = createGroup(document.createDocumentFragment(), "In this note");
    outline.className = "outline";
    headings.forEach((heading, i) => {
      heading.id = `section-${i+1}`;
      const a = make("a", heading.textContent);
      a.href = "#" + location.hash.slice(1).split("/")[0] + "/" + heading.id;
      const row = document.createElement("div");
      row.append(a);
      outline.append(row);
    });
    article.querySelector("h1")?.after(outline);
  }
  let activePage = null;
  async function render() {
    const fragment = location.hash.slice(1);
    if (fragment === "main-content") return;
    const [id, section] = fragment.split("/");
    const gen = ++pageGeneration;
    const e = entries.find(e => e.id === id) || idx;
    if (activePage === e.id &&
        (!section || document.getElementById(section))) {
      if (section) document.getElementById(section).scrollIntoView();
      else window.scrollTo(0, 0);
      return;
    }
    activePage = null;
    for (const [key,a] of navLinks) {
      if (key === e.id) {
        a.setAttribute("aria-current","page");
        for (let p = a.parentElement; p !== nav; p = p.parentElement) {
          if (p.tagName === "DETAILS") p.open = true;
        }
      } else a.removeAttribute("aria-current");
    }
    pager.replaceChildren();
    article.textContent = "Loading…";
    try {
      if (e === idx) showIndex();
      else if (!e.path) {
        article.replaceChildren(make("h1", label(e)), make("p", "Source only: a companion note has not been written for this chapter."),
          external(e.source, `Read the historical chapter (starts on p. ${e.page})`));
      } else {
        const raw = await load(e);
        if (gen !== pageGeneration) return;
        if (!window.marked || !window.DOMPurify) {
          article.replaceChildren(make("pre", raw));
        } else {
          article.innerHTML = DOMPurify.sanitize(marked.parse(raw));
          const noteUrl = new URL(e.path, document.baseURI);
          for (const [selector, attr] of [["img[src]","src"], ["a[href]","href"]]) {
            article.querySelectorAll(selector).forEach(el => {
              const value = el.getAttribute(attr);
              if (/^\.{1,2}\//.test(value)) el.setAttribute(attr, new URL(value, noteUrl).href);
            });
          }
          article.querySelectorAll("pre code").forEach(el => {
            if (el.classList.contains("language-systemverilog")) {
              el.classList.replace("language-systemverilog","language-verilog");
            }
            if (window.hljs) hljs.highlightElement(el);
          });
          addOutline();
        }
      }
      const sequence = e.number ? chapters : book.modules;
      const i = sequence.indexOf(e);
      if (i > 0) pager.append(link(sequence[i-1], "← " + label(sequence[i-1])));
      if (i >= 0 && i < sequence.length-1) pager.append(link(sequence[i+1], label(sequence[i+1]) + " →"));
      activePage = e.id;
      const target = section && document.getElementById(section);
      if (target) { target.closest("#article")?.querySelector("details.outline")?.setAttribute("open", ""); target.scrollIntoView(); }
      else window.scrollTo(0,0);
    } catch (error) {
      if (gen === pageGeneration) article.textContent = "Unable to load the note: " + error.message;
    }
  }

  async function find() {
    const gen = ++searchGeneration;
    const terms = search.value.toLowerCase().trim().split(/\s+/).filter(Boolean);
    results.replaceChildren();
    if (!terms.length) {status.textContent = ""; return;}
    status.textContent = "Searching…";
    const raw = new Map();
    const loaded = await Promise.allSettled(notes.map(async e => raw.set(e.id, await load(e))));
    if (gen !== searchGeneration) return;
    let count = 0;
    for (const e of entries.slice(1)) {
      const body = raw.get(e.id) || "";
      const hay = (label(e) + "\n" + body).toLowerCase();
      if (!terms.every(t => hay.includes(t))) continue;
      ++count;
      const b = make("button", label(e));
      b.type = "button";
      const pos = body.toLowerCase().indexOf(terms[0]);
      b.append(make("small", !e.path ? "Source only" : pos >= 0 ?
        body.slice(Math.max(0,pos-38),pos+100).replace(/\s+/g," ") : "Title match"));
      b.addEventListener("click", () => {
        location.hash = e.id; search.value = ""; find();
        article.setAttribute("tabindex","-1"); article.focus({preventScroll:true});
      });
      results.append(b);
    }
    const failed = loaded.filter(r => r.status === "rejected").length;
    status.textContent = `${count} match${count === 1 ? "" : "es"}${failed ? ` · ${failed} notes unavailable` : ""}`;
  }
  search.addEventListener("input", find);
  window.addEventListener("hashchange",render);
  render();
})();
