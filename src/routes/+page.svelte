<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  // Note the "webviewWindow" namespace in v2
  import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
  import { invoke } from "@tauri-apps/api/core";

  const appWindow = getCurrentWebviewWindow();

  let searchInput = $state<HTMLInputElement>();
  let unlistenFunctions: Array<() => void> = [];

  onMount(async () => {
    // Listen for custom window-shown event from Rust
    unlistenFunctions.push(
      await appWindow.listen("window-shown", () => {
        searchQuery = "";
        searchResults = [];
        selectedIndex = 0;
        // Multiple attempts to ensure input gets focused
        setTimeout(() => searchInput?.focus(), 50);
        setTimeout(() => searchInput?.focus(), 100);
        setTimeout(() => searchInput?.focus(), 200);
      }),
    );

    // When window is focused (shown), reset input and results, then focus
    unlistenFunctions.push(
      await appWindow.onFocusChanged(({ payload: focused }) => {
        if (focused) {
          searchQuery = "";
          searchResults = [];
          selectedIndex = 0;
          setTimeout(() => {
            searchInput?.focus();
          }, 50);
        }
      }),
    );

    // When window loses focus (hidden/blurred), reset results and hide window
    unlistenFunctions.push(
      await appWindow.listen("tauri://blur", () => {
        searchResults = [];
        invoke("hide_window");
      }),
    );

    // Focus input immediately on mount
    setTimeout(() => searchInput?.focus(), 100);
  });

  onDestroy(() => {
    unlistenFunctions.forEach((fn) => fn());
  });

  function autofocus(node: HTMLInputElement) {
    node.focus();
  }

  let searchQuery = $state("");
  let selectedIndex = $state(0);
  let searchResults = $state<SearchItem[]>([]);
  let isSearching = $state(false);
  let isLoadingMore = $state(false);
  let hasMoreResults = $state(true);
  let currentOffset = $state(0);
  let debounceTimer: number;
  let resultsList: HTMLDivElement;
  const ITEMS_PER_PAGE = 20;

  interface SearchItem {
    id?: string;
    title: string;
    path: string;
    item_type: "File" | "Folder" | "Application" | "SystemSetting";
    icon?: string;
    keywords: string[];
    last_modified?: number;
    category?: string;
    size?: number;
  }

  // Debounced search function
  function debouncedSearch(query: string) {
    clearTimeout(debounceTimer);

    if (!query.trim()) {
      searchResults = [];
      selectedIndex = 0;
      currentOffset = 0;
      hasMoreResults = true;
      return;
    }

    isSearching = true;
    debounceTimer = setTimeout(async () => {
      try {
        const results = await invoke<SearchItem[]>("search", {
          searchStr: query,
          limit: ITEMS_PER_PAGE,
          offset: 0,
        });
        searchResults = results;
        selectedIndex = 0;
        currentOffset = ITEMS_PER_PAGE;
        hasMoreResults = results.length === ITEMS_PER_PAGE;
      } catch (error) {
        console.error("Search failed:", error);
        searchResults = [];
        hasMoreResults = false;
      } finally {
        isSearching = false;
      }
    }, 30); // 30ms debounce
  }

  // Load more results for infinite scroll
  async function loadMoreResults() {
    if (!searchQuery.trim() || isLoadingMore || !hasMoreResults) {
      return;
    }

    isLoadingMore = true;

    try {
      const results = await invoke<SearchItem[]>("search", {
        searchStr: searchQuery,
        limit: ITEMS_PER_PAGE,
        offset: currentOffset,
      });

      if (results.length > 0) {
        searchResults = [...searchResults, ...results];
        currentOffset += results.length;
        hasMoreResults = results.length === ITEMS_PER_PAGE;
      } else {
        hasMoreResults = false;
      }
    } catch (error) {
      console.error("Load more failed:", error);
      hasMoreResults = false;
    } finally {
      isLoadingMore = false;
    }
  }

  // Handle scroll events for infinite scroll
  function handleScroll(event: Event) {
    const target = event.target as HTMLElement;
    const scrollTop = target.scrollTop;
    const scrollHeight = target.scrollHeight;
    const clientHeight = target.clientHeight;

    // Load more when scrolled to within 100px of bottom
    if (scrollTop + clientHeight >= scrollHeight - 100) {
      loadMoreResults();
    }
  }

  // Watch for search query changes
  $effect(() => {
    debouncedSearch(searchQuery);
  });

  const categories = [
    "Calendar",
    "Applications",
    "Actions",
    "Messages",
    "Help",
    "Mail",
    "Settings",
    "Contact",
  ];

  const startItems = [
    {
      title: "Apps",
      type: "Application",
      color: "#0078D4",
      description: "Search programs",
    },
    {
      title: "Documents",
      type: "File",
      color: "#0078D4",
      description: "Find files",
    },
    {
      title: "Folders",
      type: "Folder",
      color: "#FFC83D",
      description: "Browse paths",
    },
    {
      title: "Settings",
      type: "SystemSetting",
      color: "#86888A",
      description: "System config",
    },
  ];

  // Helper function to get icon for item type
  function getIconForItemType(itemType: string): string {
    switch (itemType) {
      case "Application":
        return "application";
      case "Folder":
        return "folder";
      case "SystemSetting":
        return "settings";
      default:
        return "file";
    }
  }

  // Helper function to get color for item type
  function getColorForItemType(itemType: string): string {
    switch (itemType) {
      case "Application":
        return "#0078D4";
      case "Folder":
        return "#FFC83D";
      case "SystemSetting":
        return "#86888A";
      default:
        return "#0078D4";
    }
  }

  // Helper function to format file path for subtitle
  function formatSubtitle(item: SearchItem): string {
    const pathParts = item.path.split("\\");
    const fileName = pathParts[pathParts.length - 1];
    const directory = pathParts.slice(0, -1).join("\\");

    if (item.item_type === "Folder") {
      return directory || item.path;
    }

    return directory ? `${directory}` : item.path;
  }

  let showActionsMenu = $state(false);
  let menuIndex = $state(0);

  function handleKeydown(e: KeyboardEvent) {
    // Disable Tab key behavior
    if (e.key === "Tab") {
      e.preventDefault();
      return;
    }

    // If actions menu is open, handle its navigation separately
    if (showActionsMenu) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        menuIndex = Math.min(menuIndex + 1, 3);
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        menuIndex = Math.max(menuIndex - 1, 0);
      } else if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        const selectedItem = searchResults[selectedIndex];
        if (!selectedItem) return;

        if (menuIndex === 0)
          invoke("open_path", { path: selectedItem.path }).then(() =>
            invoke("hide_window"),
          );
        else if (menuIndex === 1)
          invoke("show_in_folder", { path: selectedItem.path }).then(() =>
            invoke("hide_window"),
          );
        else if (menuIndex === 2)
          invoke("open_terminal", { path: selectedItem.path }).then(() =>
            invoke("hide_window"),
          );
        else if (menuIndex === 3)
          invoke("open_with_vscode", { path: selectedItem.path }).then(() =>
            invoke("hide_window"),
          );

        showActionsMenu = false;
      } else if (e.key === "Escape") {
        e.preventDefault();
        showActionsMenu = false;
      } else if (e.key.toLowerCase() === "f") {
        e.preventDefault();
        showActionsMenu = false;
      }
      return;
    }

    if (e.key === "Escape") {
      e.preventDefault();
      invoke("hide_window");
    } else if (searchResults.length === 0) {
      return;
    }

    if (e.key === "ArrowDown") {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, searchResults.length - 1);
      scrollSelectedIntoView();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
      scrollSelectedIntoView();
    } else if (e.key === "Enter") {
      e.preventDefault();
      const selectedItem = searchResults[selectedIndex];
      if (selectedItem)
        invoke("open_path", { path: selectedItem.path }).then(() =>
          invoke("hide_window"),
        );
    } else if (e.key === " " && e.ctrlKey) {
      // Using Ctrl+Space for opening to allow spaces in search query,
      // but if user specifically wants just 'Space' after selection:
      e.preventDefault();
      const selectedItem = searchResults[selectedIndex];
      if (selectedItem)
        invoke("open_path", { path: selectedItem.path }).then(() =>
          invoke("hide_window"),
        );
    } else if (e.key.toLowerCase() === "f" && (e.ctrlKey || e.altKey)) {
      // Using Ctrl+F or Alt+F to trigger actions for the selected item
      e.preventDefault();
      showActionsMenu = true;
      menuIndex = 0;
    }
  }

  function scrollSelectedIntoView() {
    setTimeout(() => {
      const selectedElement = document.querySelector(".result-item.selected");
      if (selectedElement) {
        selectedElement.scrollIntoView({
          block: "nearest",
          behavior: "smooth",
        });
      }
    }, 0);
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="spotlight-backdrop">
  <div class="spotlight-container">
    <!-- Search Bar -->
    <div class="search-bar">
      <svg class="search-icon" viewBox="0 0 20 20" fill="none">
        <path
          d="M8.5 3a5.5 5.5 0 103.658 9.596l3.873 3.873a.75.75 0 001.06-1.06l-3.873-3.873A5.5 5.5 0 008.5 3zM4 8.5a4.5 4.5 0 119 0 4.5 4.5 0 01-9 0z"
          fill="currentColor"
        />
      </svg>
      <div class="search-input-wrapper">
        <input
          bind:this={searchInput}
          type="text"
          class="search-input"
          bind:value={searchQuery}
          use:autofocus
          placeholder="Search"
        />
        {#if isSearching}
          <div class="loading-indicator">
            <svg class="spinner" viewBox="0 0 24 24">
              <circle
                cx="12"
                cy="12"
                r="10"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
              />
              <path
                fill="currentColor"
                stroke="currentColor"
                stroke-width="2"
                d="M12 2a10 10 0 0110 10h-2a8 8 0 00-8-8V2z"
              />
            </svg>
          </div>
        {/if}
      </div>
    </div>

    <!-- Results List -->
    <div class="results-list" bind:this={resultsList} onscroll={handleScroll}>
      {#if !searchQuery.trim() && !isSearching}
        <div class="welcome-section">
          <div class="welcome-header">
            <h3>Quick search</h3>
          </div>
          <div class="start-grid">
            {#each startItems as item}
              {@const iconType = getIconForItemType(item.type)}
              <div
                class="start-card"
                role="button"
                tabindex="-1"
                onclick={() => (searchQuery = item.title.toLowerCase())}
                onkeydown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    searchQuery = item.title.toLowerCase();
                  }
                }}
              >
                <div class="start-card-icon">
                  {#if iconType === "application"}
                    <svg
                      viewBox="0 0 32 32"
                      style="background: {item.color}; border-radius: 6px; padding: 6px;"
                    >
                      <path d="M8 8h16v16H8z" fill="white" fill-opacity="0.2" />
                      <rect
                        x="10"
                        y="10"
                        width="12"
                        height="12"
                        rx="1"
                        fill="white"
                      />
                    </svg>
                  {:else if iconType === "settings"}
                    <svg viewBox="0 0 32 32">
                      <circle cx="16" cy="16" r="12" fill={item.color} />
                      <path
                        d="M16 8v16M8 16h16"
                        stroke="white"
                        stroke-width="2"
                      />
                    </svg>
                  {:else if iconType === "folder"}
                    <svg viewBox="0 0 32 32">
                      <path
                        d="M4 8a2 2 0 0 1 2-2h6l3 3h11a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8z"
                        fill={item.color}
                      />
                    </svg>
                  {:else}
                    <svg viewBox="0 0 32 32">
                      <path
                        d="M6 4h14l6 6v18a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"
                        fill={item.color}
                        fill-opacity="0.8"
                      />
                      <path d="M20 4v6h6" fill="white" fill-opacity="0.3" />
                    </svg>
                  {/if}
                </div>
                <div class="start-card-content">
                  <span class="start-card-title">{item.title}</span>
                  <span class="start-card-desc">{item.description}</span>
                </div>
              </div>
            {/each}
          </div>

          <div class="guidance-tip">
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              style="width: 14px; height: 14px;"
            >
              <circle cx="12" cy="12" r="10" />
              <path d="M12 16v-4M12 8h.01" />
            </svg>
            <span
              >Tip: Type to search for files, folders, or local apps instantly.</span
            >
          </div>
        </div>
      {:else if searchQuery.trim() && searchResults.length === 0 && !isSearching}
        <div class="no-results">
          <svg viewBox="0 0 24 24" fill="none" class="no-results-icon">
            <circle
              cx="11"
              cy="11"
              r="8"
              stroke="currentColor"
              stroke-width="2"
            />
            <path d="m21 21-4.35-4.35" stroke="currentColor" stroke-width="2" />
          </svg>
          <p>No results found for "{searchQuery}"</p>
        </div>
      {:else}
        {#each searchResults as result, index}
          {@const iconType = getIconForItemType(result.item_type)}
          {@const iconColor = getColorForItemType(result.item_type)}
          <div
            class="result-item"
            class:selected={index === selectedIndex}
            role="button"
            tabindex="-1"
            onclick={() => (selectedIndex = index)}
            onkeydown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                invoke("open_path", { path: result.path });
              }
            }}
            ondblclick={() => invoke("open_path", { path: result.path })}
          >
            {#if showActionsMenu && index === selectedIndex}
              <div class="actions-overlay">
                <div class="actions-menu">
                  <div class="menu-item" class:active={menuIndex === 0}>
                    <svg
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="2"
                      ><path
                        d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"
                      /><polyline points="15 3 21 3 21 9" /><line
                        x1="10"
                        y1="14"
                        x2="21"
                        y2="3"
                      /></svg
                    >
                    <span>Open {result.item_type}</span>
                    <span class="shortcut">Enter</span>
                  </div>
                  <div class="menu-item" class:active={menuIndex === 1}>
                    <svg
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="2"
                      ><path
                        d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"
                      /></svg
                    >
                    <span>Open file location</span>
                    <span class="shortcut">↓</span>
                  </div>
                  <div class="menu-item" class:active={menuIndex === 2}>
                    <svg
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="2"
                      ><polyline points="4 17 10 11 4 5" /><line
                        x1="12"
                        y1="19"
                        x2="20"
                        y2="19"
                      /></svg
                    >
                    <span>Open in Terminal</span>
                    <span class="shortcut">↓</span>
                  </div>
                  <div class="menu-item" class:active={menuIndex === 3}>
                    <svg
                      viewBox="0 0 24 24"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="2"
                      ><rect
                        x="3"
                        y="3"
                        width="18"
                        height="18"
                        rx="2"
                        ry="2"
                      /><line x1="9" y1="3" x2="9" y2="21" /><path
                        d="M12 12l3-3 3 3-3 3-3-3z"
                      /></svg
                    >
                    <span>Open with Visual Studio Code</span>
                    <span class="shortcut">↓</span>
                  </div>
                </div>
              </div>
            {/if}
            <div class="result-icon">
              {#if iconType === "application"}
                <svg
                  viewBox="0 0 32 32"
                  style="background: {iconColor}; border-radius: 6px; padding: 4px;"
                >
                  <path d="M8 8h16v16H8z" fill="white" fill-opacity="0.2" />
                  <rect
                    x="10"
                    y="10"
                    width="12"
                    height="12"
                    rx="1"
                    fill="white"
                  />
                </svg>
              {:else if iconType === "settings"}
                <svg viewBox="0 0 32 32">
                  <circle cx="16" cy="16" r="12" fill={iconColor} />
                  <path d="M16 8v16M8 16h16" stroke="white" stroke-width="2" />
                </svg>
              {:else if iconType === "folder"}
                <svg viewBox="0 0 32 32">
                  <path
                    d="M4 8a2 2 0 0 1 2-2h6l3 3h11a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8z"
                    fill={iconColor}
                  />
                </svg>
              {:else}
                <svg viewBox="0 0 32 32">
                  <path
                    d="M6 4h14l6 6v18a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"
                    fill={iconColor}
                    fill-opacity="0.8"
                  />
                  <path d="M20 4v6h6" fill="white" fill-opacity="0.3" />
                </svg>
              {/if}
            </div>

            <div class="result-content">
              <span class="result-title">{result.title}</span>
              <span class="result-subtitle">{formatSubtitle(result)}</span>
            </div>

            <div class="result-actions">
              <!-- Open Path -->
              <button
                class="action-btn"
                tabindex="-1"
                title="Open {result.item_type}"
                onclick={(e) => {
                  e.stopPropagation();
                  invoke("open_path", { path: result.path });
                }}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                >
                  <path
                    d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"
                  />
                  <polyline points="15 3 21 3 21 9" />
                  <line x1="10" y1="14" x2="21" y2="3" />
                </svg>
              </button>

              <!-- Show in Folder -->
              <button
                class="action-btn"
                tabindex="-1"
                title="Open file location"
                onclick={(e) => {
                  e.stopPropagation();
                  invoke("show_in_folder", { path: result.path });
                }}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                >
                  <path
                    d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"
                  />
                </svg>
              </button>

              <!-- Open Terminal -->
              <button
                class="action-btn"
                tabindex="-1"
                title="Open in Terminal"
                onclick={(e) => {
                  e.stopPropagation();
                  invoke("open_terminal", { path: result.path });
                }}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                >
                  <polyline points="4 17 10 11 4 5" />
                  <line x1="12" y1="19" x2="20" y2="19" />
                </svg>
              </button>

              <!-- Open with VS Code -->
              <button
                class="action-btn"
                tabindex="-1"
                title="Open with VS Code"
                onclick={(e) => {
                  e.stopPropagation();
                  invoke("open_with_vscode", { path: result.path });
                }}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="2"
                >
                  <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />
                  <line x1="9" y1="3" x2="9" y2="21" />
                  <path d="M12 12l3-3 3 3-3 3-3-3z" />
                </svg>
              </button>
            </div>

            <div class="result-meta">
              <span class="result-type">{result.item_type}</span>
            </div>
          </div>
        {/each}

        {#if isLoadingMore}
          <div class="loading-more">
            <svg class="spinner" viewBox="0 0 24 24">
              <circle
                cx="12"
                cy="12"
                r="10"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
              />
              <path
                fill="currentColor"
                stroke="currentColor"
                stroke-width="2"
                d="M12 2a10 10 0 0110 10h-2a8 8 0 00-8-8V2z"
              />
            </svg>
            <span>Loading more results...</span>
          </div>
        {:else if searchResults.length > 0 && !hasMoreResults}
          <div class="end-of-results">
            <span>No more results</span>
          </div>
        {/if}
      {/if}
    </div>
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    background: transparent !important;
    margin: 0;
    padding: 0;
    overflow: hidden;
  }

  :root {
    font-family:
      "Segoe UI Variable Display",
      "Segoe UI",
      system-ui,
      -apple-system,
      sans-serif;
    font-size: 14px;
    line-height: 1.5;
    font-weight: 400;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
  }

  * {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
  }

  .spotlight-backdrop {
    position: fixed;
    inset: 0;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    background: transparent;
  }

  .spotlight-container {
    width: 100%;
    height: 100%;
    background: linear-gradient(180deg, #2b2b2b 0%, #242424 100%);
    backdrop-filter: blur(60px);
    -webkit-backdrop-filter: blur(60px);
    border: 1px solid rgba(255, 255, 255, 0.08);
    box-shadow:
      0 8px 32px rgba(0, 0, 0, 0.6),
      0 0 0 1px rgba(0, 0, 0, 0.4),
      inset 0 1px 0 rgba(255, 255, 255, 0.05);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  /* Search Bar */
  .search-bar {
    display: flex;
    align-items: center;
    padding: 12px 16px;
    gap: 12px;
    background: rgba(255, 255, 255, 0.03);
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .search-icon {
    width: 20px;
    height: 20px;
    color: rgba(255, 255, 255, 0.6);
    flex-shrink: 0;
  }

  .search-input-wrapper {
    flex: 1;
    display: flex;
    align-items: center;
    position: relative;
  }

  .search-input {
    background: transparent;
    border: none;
    outline: none;
    font-size: 18px;
    font-weight: 400;
    color: #ffffff;
    width: 95%;
    min-width: 30px;
    font-family: inherit;
  }

  .search-input::placeholder {
    color: rgba(255, 255, 255, 0.4);
  }

  /* Results List */
  .results-list {
    flex: 1;
    overflow-y: auto;
    padding: 0 8px 8px 8px;
    background: transparent;
    margin-top: 8px; /* Gap from search bar */
  }

  .result-item {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 10px 12px;
    gap: 12px;
    background: transparent;
    border: none;
    border-radius: 4px; /* Rounded corners for items */
    cursor: pointer;
    text-align: left;
    transition: background 0.08s ease;
    font-family: inherit;
    position: relative;
    margin-bottom: 2px;
  }

  .result-item:hover {
    background: rgba(255, 255, 255, 0.06);
  }

  .result-item.selected {
    background: rgba(255, 255, 255, 0.08);
  }

  .result-item.selected::after {
    display: none; /* Removing the old blue bar style */
  }

  .result-icon {
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .result-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .result-title {
    font-size: 14px;
    font-weight: 400;
    color: #ffffff;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-subtitle {
    font-size: 12px;
    font-weight: 400;
    color: rgba(255, 255, 255, 0.5);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-left: 8px;
  }

  .action-btn {
    width: 32px;
    height: 32px;
    border-radius: 4px;
    border: none;
    background: rgba(255, 255, 255, 0.05);
    color: rgba(255, 255, 255, 0.7);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: all 0.1s ease;
  }

  .action-btn:hover {
    background: rgba(255, 255, 255, 0.15);
    color: #ffffff;
    transform: scale(1.05);
  }

  .action-btn svg {
    width: 16px;
    height: 16px;
  }

  .result-meta {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .result-type {
    font-size: 11px;
    font-weight: 400;
    color: rgba(255, 255, 255, 0.4);
    text-transform: capitalize;
    letter-spacing: 0.3px;
  }

  /* ... remaining styles (loading, spinner, no-results, scrollbar) ... */

  .loading-indicator {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .spinner {
    width: 16px;
    height: 16px;
    color: rgba(255, 255, 255, 0.5);
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  .no-results {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px;
    text-align: center;
    color: rgba(255, 255, 255, 0.4);
  }

  .no-results-icon {
    width: 48px;
    height: 48px;
    margin-bottom: 12px;
    color: rgba(255, 255, 255, 0.3);
  }

  .no-results p {
    font-size: 14px;
    font-weight: 400;
    margin: 0;
    color: rgba(255, 255, 255, 0.5);
  }

  .loading-more {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 16px;
    color: rgba(255, 255, 255, 0.4);
    font-size: 13px;
  }

  .loading-more .spinner {
    width: 16px;
    height: 16px;
  }

  .end-of-results {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    color: rgba(255, 255, 255, 0.3);
    font-size: 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    margin-top: 8px;
  }

  .results-list::-webkit-scrollbar {
    width: 10px;
  }

  .results-list::-webkit-scrollbar-track {
    background: transparent;
  }

  .results-list::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 5px;
    border: 3px solid transparent;
    background-clip: padding-box;
  }

  .results-list::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.2);
    background-clip: padding-box;
  }

  /* Welcome Section */
  .welcome-section {
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
    animation: fadeIn 0.3s ease-out;
  }

  @keyframes fadeIn {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .welcome-header h3 {
    font-size: 13px;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.9);
    letter-spacing: 0.02em;
  }

  .start-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .start-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .start-card:hover {
    background: rgba(255, 255, 255, 0.08);
    border-color: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
  }

  .start-card-icon {
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .start-card-icon svg {
    width: 32px;
    height: 32px;
  }

  .start-card-content {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .start-card-title {
    font-size: 13px;
    font-weight: 500;
    color: #ffffff;
  }

  .start-card-desc {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.5);
  }

  .guidance-tip {
    margin-top: 12px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px;
    background: rgba(96, 205, 255, 0.06);
    border-radius: 6px;
    color: #60cdff;
    font-size: 12px;
  }

  /* Actions Overlay */
  .actions-overlay {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 100;
    display: flex;
    flex-direction: column;
    background: #2b2b2b;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.6);
    padding: 6px;
    animation: slideIn 0.1s ease-out;
  }

  @keyframes slideIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .actions-menu {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border-radius: 4px;
    color: rgba(255, 255, 255, 0.8);
    transition: all 0.1s ease;
    cursor: default;
  }

  .menu-item.active {
    background: rgba(255, 255, 255, 0.1);
    color: #ffffff;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .menu-item svg {
    width: 20px;
    height: 20px;
    color: #60cdff;
  }

  .menu-item span {
    font-size: 14px;
    font-weight: 400;
  }

  .menu-item .shortcut {
    margin-left: auto;
    font-size: 11px;
    background: rgba(255, 255, 255, 0.1);
    padding: 2px 7px;
    border-radius: 3px;
    color: rgba(255, 255, 255, 0.4);
    font-family: inherit;
  }
</style>
