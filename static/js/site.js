(() => {
  const root = document.documentElement;
  const $ = (selector, scope = document) => scope.querySelector(selector);
  const $$ = (selector, scope = document) => [...scope.querySelectorAll(selector)];

  // Theme: light, dark, or following the system.
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const applyTheme = (mode) => {
    const resolved = mode === "system" ? (systemDark.matches ? "dark" : "light") : mode;
    root.setAttribute("data-bs-theme", resolved);
    root.toggleAttribute("data-theme-persisted", mode !== "system");
    for (const link of $$("link[data-code-theme]")) {
      link.media = link.dataset.codeTheme === resolved ? "all" : "not all";
    }
    for (const item of $$(".dropdown-item[data-theme-mode]")) {
      item.classList.toggle("active", item.dataset.themeMode === mode);
    }
  };
  const currentMode = () => (root.hasAttribute("data-theme-persisted") ? root.getAttribute("data-bs-theme") : "system");
  applyTheme(currentMode());
  systemDark.addEventListener("change", () => {
    if (currentMode() === "system") applyTheme("system");
  });

  const modeToggle = $("#mode-toggle");
  const modeMenu = modeToggle.nextElementSibling;
  const setModeMenu = (open) => {
    modeMenu.classList.toggle("show", open);
    modeToggle.setAttribute("aria-expanded", String(open));
  };
  modeToggle.addEventListener("click", (event) => {
    event.stopPropagation();
    setModeMenu(!modeMenu.classList.contains("show"));
  });
  document.addEventListener("click", () => setModeMenu(false));
  for (const item of $$(".dropdown-item[data-theme-mode]")) {
    item.addEventListener("click", () => {
      const mode = item.dataset.themeMode;
      applyTheme(mode);
      try {
        if (mode === "system") localStorage.removeItem("theme");
        else localStorage.setItem("theme", mode);
      } catch {
        // Storage can be unavailable (private mode); the choice then lasts for this page only.
      }
    });
  }

  // Sidebar on narrow screens.
  const mask = $("body > #mask");
  const setSidebar = (open) => {
    document.body.toggleAttribute("sidebar-display", open);
    mask.classList.toggle("d-none", !open);
  };
  $("#sidebar-trigger").addEventListener("click", () => setSidebar(true));
  mask.addEventListener("click", () => setSidebar(false));

  // Back to top.
  const backToTop = $("#back-to-top");
  addEventListener("scroll", () => backToTop.classList.toggle("show", scrollY > 50), { passive: true });
  backToTop.addEventListener("click", () => scrollTo({ top: 0 }));

  // Search: results replace the page content while a query is typed.
  const searchInput = $("#search-input");
  const search = $("#search");
  const searchCancel = $("#search-cancel");
  const resultWrapper = $("#search-result-wrapper");
  const results = $("#search-results");
  const hints = $("#search-hints");
  const pageParts = $$("#main-wrapper .container > .row");
  const mobileBarParts = [$("#sidebar-trigger"), $("#topbar-title"), $("#search-trigger")];

  const showResults = (show) => {
    resultWrapper.classList.toggle("d-none", !show);
    for (const part of pageParts) part.classList.toggle("d-none", show);
  };
  const setMobileSearch = (open) => {
    for (const part of mobileBarParts) part.classList.toggle("d-none", open);
    search.classList.toggle("d-flex", open);
    searchCancel.classList.toggle("d-block", open);
  };

  let documents;
  const loadDocuments = () =>
    (documents ??= fetch(searchInput.dataset.index)
      .then((response) => {
        if (!response.ok) throw new Error(`Search index: HTTP ${response.status}`);
        return response.json();
      })
      .then((items) => {
        // Posts are listed once per section that shows them; keep one of each.
        const posts = items.filter((item) => /^\/posts\/[^/]+\/$/.test(new URL(item.url).pathname) && item.title);
        return [...new Map(posts.map((item) => [item.url, item])).values()];
      })
      .catch((error) => {
        documents = undefined;
        throw error;
      }));

  const snippet = (body, index, length) => {
    const start = Math.max(0, index - 30);
    return (start > 0 ? "…" : "") + body.slice(start, start + length).trim();
  };

  const runSearch = async () => {
    const query = searchInput.value.trim().toLowerCase();
    if (!query) {
      results.replaceChildren();
      hints.classList.remove("d-none");
      if (!search.classList.contains("d-flex")) showResults(false);
      return;
    }
    hints.classList.add("d-none");
    showResults(true);
    let items;
    try {
      items = await loadDocuments();
    } catch {
      if (searchInput.value.trim().toLowerCase() === query) {
        results.textContent = "검색 색인을 불러오지 못했습니다. 다시 입력해 시도해 주세요.";
      }
      return;
    }
    if (searchInput.value.trim().toLowerCase() !== query) return;

    const found = [];
    for (const item of items) {
      const body = (item.body ?? "").replace(/\s+/g, " ");
      const description = item.description ?? "";
      const inHeader = `${item.title}\n${description}`.toLowerCase().includes(query);
      const at = body.toLowerCase().indexOf(query);
      if (inHeader || at >= 0) found.push({ item, text: at >= 0 ? snippet(body, at, 200) : description });
    }

    if (found.length === 0) {
      const empty = document.createElement("p");
      empty.className = "mt-5";
      empty.textContent = "검색 결과가 없습니다.";
      results.replaceChildren(empty);
      return;
    }
    results.replaceChildren(
      ...found.map(({ item, text }) => {
        const article = document.createElement("article");
        article.className = "px-1 px-sm-2 px-lg-4 px-xl-0";
        const header = document.createElement("header");
        const heading = document.createElement("h2");
        const link = document.createElement("a");
        link.href = new URL(item.url).pathname;
        link.textContent = item.title;
        heading.append(link);
        header.append(heading);
        const paragraph = document.createElement("p");
        paragraph.textContent = text;
        article.append(header, paragraph);
        return article;
      }),
    );
  };

  searchInput.addEventListener("input", runSearch);
  $("#search-trigger").addEventListener("click", () => {
    setMobileSearch(true);
    showResults(true);
    searchInput.focus();
  });
  searchCancel.addEventListener("click", () => {
    searchInput.value = "";
    results.replaceChildren();
    hints.classList.remove("d-none");
    setMobileSearch(false);
    showResults(false);
  });

  // Reset mobile drawer and search bar when crossing back to desktop width.
  matchMedia("(min-width: 850px)").addEventListener("change", (event) => {
    if (event.matches) {
      setSidebar(false);
      setMobileSearch(false);
      if (!searchInput.value.trim()) showResults(false);
    } else if (!resultWrapper.classList.contains("d-none")) {
      setMobileSearch(true);
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    setModeMenu(false);
    setSidebar(false);
    if (!resultWrapper.classList.contains("d-none") || document.activeElement === searchInput) {
      searchCancel.click();
      searchInput.blur();
    }
  });

  // Copy the post link.
  const copyLink = $(".share-icons #copy-link");
  if (copyLink) {
    const title = copyLink.title;
    copyLink.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(location.href.split("#")[0]);
      } catch {
        return;
      }
      copyLink.title = copyLink.dataset.titleSucceed;
      const icon = $("i", copyLink);
      icon.className = "fa-fw fas fa-check pe-none fs-6";
      setTimeout(() => {
        copyLink.title = title;
        icon.className = "fa-fw fas fa-link pe-none fs-6";
      }, 2000);
    });
  }

  // Code blocks: header with the language name and a copy button.
  const languageNames = {
    shellscript: "Shell",
    shellsession: "Console",
    console: "Console",
    yaml: "YAML",
    json: "JSON",
    toml: "TOML",
    sql: "SQL",
    html: "HTML",
    css: "CSS",
    hcl: "HCL",
    javascript: "JavaScript",
    typescript: "TypeScript",
    cpp: "C++",
    csharp: "C#",
    plain: "Text",
  };
  for (const pre of $$(".content pre.giallo")) {
    const language = $("code", pre)?.dataset.lang || "";
    const wrapper = document.createElement("div");
    wrapper.className = `language-${language || "plaintext"} highlighter-rouge`;

    const header = document.createElement("div");
    header.className = "code-header";
    const label = document.createElement("span");
    label.dataset.labelText =
      languageNames[language] ?? (language ? language[0].toUpperCase() + language.slice(1) : "Text");
    label.innerHTML = '<i class="fas fa-code fa-fw small"></i>';
    const copy = document.createElement("button");
    copy.setAttribute("aria-label", "copy");
    copy.innerHTML = '<i class="far fa-clipboard"></i>';
    copy.addEventListener("click", async () => {
      try {
        const code = pre.cloneNode(true);
        for (const number of $$(".giallo-ln", code)) number.remove();
        await navigator.clipboard.writeText(code.textContent);
      } catch {
        return;
      }
      copy.innerHTML = '<i class="fas fa-check"></i>';
      setTimeout(() => (copy.innerHTML = '<i class="far fa-clipboard"></i>'), 2000);
    });
    header.append(label, copy);

    const highlight = document.createElement("div");
    highlight.className = "highlight";
    pre.before(wrapper);
    highlight.append(pre);
    wrapper.append(header, highlight);
  }

  // Wide tables scroll inside their own box.
  for (const table of $$(".content table")) {
    const wrapper = document.createElement("div");
    wrapper.className = "table-wrapper";
    table.before(wrapper);
    wrapper.append(table);
  }

  // Table of contents: marks the last heading scrolled past; a popup on narrow screens.
  const toc = $("#panel-wrapper #toc");
  if (toc) {
    const popup = $("#toc-popup");
    const list = $(".toc-list", toc).cloneNode(true);
    $("#toc-popup-content").append(list);
    const popupLinks = $$("a", list);
    const resolveHeading = (link) => {
      const raw = link.getAttribute("href")?.slice(1);
      if (!raw) return null;
      const heading = document.getElementById(raw);
      if (heading) return heading;
      try {
        return document.getElementById(decodeURIComponent(raw));
      } catch {
        return null;
      }
    };
    const entries = $$("a", toc)
      .map((link, index) => ({ link, popupLink: popupLinks[index], heading: resolveHeading(link) }))
      .filter((entry) => entry.heading);
    const update = () => {
      let active = null;
      for (const entry of entries) {
        if (entry.heading.getBoundingClientRect().top <= 80) active = entry;
      }
      for (const entry of entries) {
        entry.link.classList.toggle("is-active-link", entry === active);
        entry.popupLink.classList.toggle("is-active-link", entry === active);
      }
    };
    addEventListener("scroll", update, { passive: true });
    update();

    $("#toc-solo-trigger").addEventListener("click", () => {
      update();
      popup.showModal();
    });
    $("#toc-popup-close").addEventListener("click", () => popup.close());
    popup.addEventListener("click", (event) => {
      if (event.target === popup || event.target.closest("a")) popup.close();
    });
  }
})();
