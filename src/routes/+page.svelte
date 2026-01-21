<script lang="ts">
  import { onMount } from 'svelte';
  // Note the "webviewWindow" namespace in v2
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import { invoke } from '@tauri-apps/api/core';

  const appWindow = getCurrentWebviewWindow()

  onMount(async () => {
    // Show the window once Svelte is mounted
    await appWindow.show();
    
    // Optional: Focus the window so it pops to the front
    await appWindow.setFocus();
  });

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
        const results = await invoke<SearchItem[]>('search', {
          searchStr: query,
          limit: ITEMS_PER_PAGE,
          offset: 0
        });
        searchResults = results;
        selectedIndex = 0;
        currentOffset = ITEMS_PER_PAGE;
        hasMoreResults = results.length === ITEMS_PER_PAGE;
      } catch (error) {
        console.error('Search failed:', error);
        searchResults = [];
        hasMoreResults = false;
      } finally {
        isSearching = false;
      }
    }, 500); // 500ms debounce
  }

  // Load more results for infinite scroll
  async function loadMoreResults() {
    if (!searchQuery.trim() || isLoadingMore || !hasMoreResults) {
      return;
    }

    isLoadingMore = true;
    
    try {
      const results = await invoke<SearchItem[]>('search', {
        searchStr: searchQuery,
        limit: ITEMS_PER_PAGE,
        offset: currentOffset
      });
      
      if (results.length > 0) {
        searchResults = [...searchResults, ...results];
        currentOffset += results.length;
        hasMoreResults = results.length === ITEMS_PER_PAGE;
      } else {
        hasMoreResults = false;
      }
    } catch (error) {
      console.error('Load more failed:', error);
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
    "Contact"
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
        return "#007AFF";
      case "Folder":
        return "#FFD60A";
      case "SystemSetting":
        return "#8E8E93";
      default:
        return "#34C759";
    }
  }

  // Helper function to format file path for subtitle
  function formatSubtitle(item: SearchItem): string {
    const pathParts = item.path.split('\\');
    const fileName = pathParts[pathParts.length - 1];
    const directory = pathParts.slice(0, -1).join('\\');
    
    if (item.item_type === "Folder") {
      return directory || item.path;
    }
    
    return directory ? `${directory}` : item.path;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (searchResults.length === 0) return;
    
    if (e.key === "ArrowDown") {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, searchResults.length - 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
    } else if (e.key === "Enter") {
      e.preventDefault();
      // Handle item selection - you can add invoke command to open the selected item
      const selectedItem = searchResults[selectedIndex];
      if (selectedItem) {
        console.log('Selected:', selectedItem);
        // You could invoke a Tauri command to open the file/folder here
      }
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="spotlight-backdrop">
  <div class="spotlight-container">
    <!-- Search Bar -->
    <div class="search-bar">
      <svg class="search-icon" viewBox="0 0 20 20" fill="none">
        <path d="M8.5 3a5.5 5.5 0 103.658 9.596l3.873 3.873a.75.75 0 001.06-1.06l-3.873-3.873A5.5 5.5 0 008.5 3zM4 8.5a4.5 4.5 0 119 0 4.5 4.5 0 01-9 0z" fill="currentColor"/>
      </svg>
      <div class="search-input-wrapper">
        <input
          type="text"
          class="search-input"
          bind:value={searchQuery}
          autofocus
          placeholder="Search files, folders, and applications..."
        />
        {#if isSearching}
          <div class="loading-indicator">
            <svg class="spinner" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2"/>
              <path fill="currentColor" stroke="currentColor" stroke-width="2" d="M12 2a10 10 0 0110 10h-2a8 8 0 00-8-8V2z"/>
            </svg>
          </div>
        {/if}
      </div>
    </div>

    <!-- Category Chips -->
    <div class="categories-wrapper">
      <div class="categories">
        {#each categories as category}
          <button class="category-chip">{category}</button>
        {/each}
      </div>
    </div>

    <!-- Results List -->
    <div class="results-list" bind:this={resultsList} onscroll={handleScroll}>
      {#if searchQuery.trim() && searchResults.length === 0 && !isSearching}
        <div class="no-results">
          <svg viewBox="0 0 24 24" fill="none" class="no-results-icon">
            <circle cx="11" cy="11" r="8" stroke="currentColor" stroke-width="2"/>
            <path d="m21 21-4.35-4.35" stroke="currentColor" stroke-width="2"/>
          </svg>
          <p>No results found for "{searchQuery}"</p>
        </div>
      {:else}
        {#each searchResults as result, index}
          {@const iconType = getIconForItemType(result.item_type)}
          {@const iconColor = getColorForItemType(result.item_type)}
          <button
            class="result-item"
            class:selected={index === selectedIndex}
            onclick={() => selectedIndex = index}
          >
            <div class="result-icon">
              {#if iconType === "application"}
                <svg viewBox="0 0 32 32" style="background: {iconColor}; border-radius: 8px;">
                  <rect x="8" y="8" width="16" height="16" rx="2" fill="white"/>
                  <rect x="10" y="12" width="12" height="2" fill="{iconColor}"/>
                  <rect x="10" y="16" width="8" height="2" fill="{iconColor}"/>
                </svg>
              {:else if iconType === "settings"}
                <svg viewBox="0 0 32 32" style="background: linear-gradient(180deg, #EBEBEB 0%, #D1D1D6 100%); border-radius: 8px;">
                  <circle cx="16" cy="16" r="6" fill="none" stroke="#8E8E93" stroke-width="2"/>
                  <g fill="#8E8E93">
                    <rect x="15" y="4" width="2" height="5" rx="1"/>
                    <rect x="15" y="23" width="2" height="5" rx="1"/>
                    <rect x="4" y="15" width="5" height="2" rx="1"/>
                    <rect x="23" y="15" width="5" height="2" rx="1"/>
                    <rect x="7.5" y="7.5" width="2" height="5" rx="1" transform="rotate(-45 8.5 10)"/>
                    <rect x="21" y="21" width="2" height="5" rx="1" transform="rotate(-45 22 23.5)"/>
                    <rect x="7.5" y="21" width="5" height="2" rx="1" transform="rotate(-45 10 22)"/>
                    <rect x="21" y="7.5" width="5" height="2" rx="1" transform="rotate(-45 23.5 8.5)"/>
                  </g>
                </svg>
              {:else if iconType === "folder"}
                <svg viewBox="0 0 32 32">
                  <path d="M4 10c0-2 1-3 3-3h6l2 3h10c2 0 3 1 3 3v10c0 2-1 3-3 3H7c-2 0-3-1-3-3V10z" fill="#FFD60A"/>
                  <path d="M4 13h24v10c0 2-1 3-3 3H7c-2 0-3-1-3-3V13z" fill="#FFCC00"/>
                </svg>
              {:else}
                <svg viewBox="0 0 32 32" style="background: white; border-radius: 8px; border: 1px solid #E5E5EA;">
                  <rect x="8" y="6" width="16" height="20" rx="1" fill="none" stroke="#C7C7CC" stroke-width="1"/>
                  <rect x="10" y="10" width="12" height="1" fill="#C7C7CC"/>
                  <rect x="10" y="13" width="12" height="1" fill="#C7C7CC"/>
                  <rect x="10" y="16" width="8" height="1" fill="#C7C7CC"/>
                </svg>
              {/if}
            </div>

            <div class="result-content">
              <span class="result-title">{result.title}</span>
              <span class="result-subtitle">{formatSubtitle(result)}</span>
            </div>

            <div class="result-meta">
              <span class="result-type">{result.item_type}</span>
            </div>
          </button>
        {/each}
        
        {#if isLoadingMore}
          <div class="loading-more">
            <svg class="spinner" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2"/>
              <path fill="currentColor" stroke="currentColor" stroke-width="2" d="M12 2a10 10 0 0110 10h-2a8 8 0 00-8-8V2z"/>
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
  :global(html), :global(body) {
    background: transparent !important;
    margin: 0;
    padding: 0;
    overflow: hidden;
  }

  :root {
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Helvetica Neue", Arial, sans-serif;
    font-size: 13px;
    line-height: 1.4;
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
    background: rgba(255, 255, 255, 0.72);
    backdrop-filter: blur(50px) saturate(180%);
    -webkit-backdrop-filter: blur(50px) saturate(180%);
    border-radius: 12px;
    box-shadow:
      0 0 0 0.5px rgba(0, 0, 0, 0.08),
      0 24px 60px rgba(0, 0, 0, 0.25),
      0 12px 24px rgba(0, 0, 0, 0.15),
      inset 0 0 0 0.5px rgba(255, 255, 255, 0.5);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  /* Search Bar */
  .search-bar {
    display: flex;
    align-items: center;
    padding: 14px 16px;
    gap: 10px;
    border-bottom: 0.5px solid rgba(0, 0, 0, 0.1);
  }

  .search-icon {
    width: 22px;
    height: 22px;
    color: rgba(0, 0, 0, 0.4);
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
    font-size: 22px;
    font-weight: 300;
    color: #1d1d1f;
    width: auto;
    min-width: 30px;
    font-family: inherit;
    letter-spacing: -0.02em;
  }

  .autocomplete-hint {
    font-size: 22px;
    font-weight: 300;
    color: rgba(0, 0, 0, 0.35);
    white-space: nowrap;
    letter-spacing: -0.02em;
  }

  /* Categories */
  .categories-wrapper {
    padding: 10px 12px;
    border-bottom: 0.5px solid rgba(0, 0, 0, 0.08);
    overflow-x: auto;
    scrollbar-width: none;
  }

  .categories-wrapper::-webkit-scrollbar {
    display: none;
  }

  .categories {
    display: flex;
    gap: 6px;
  }

  .category-chip {
    padding: 5px 12px;
    background: rgba(0, 0, 0, 0.05);
    border: none;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 500;
    color: rgba(0, 0, 0, 0.85);
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.15s ease;
    font-family: inherit;
  }

  .category-chip:hover {
    background: rgba(0, 0, 0, 0.1);
  }

  /* Results List */
  .results-list {
    flex: 1;
    overflow-y: auto;
    padding: 4px 0;
  }

  .result-item {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 8px 16px;
    gap: 12px;
    background: transparent;
    border: none;
    cursor: pointer;
    text-align: left;
    transition: background 0.1s ease;
    font-family: inherit;
  }

  .result-item:hover {
    background: rgba(0, 0, 0, 0.04);
  }

  .result-item.selected {
    background: linear-gradient(
      180deg,
      rgba(0, 122, 255, 0.12) 0%,
      rgba(0, 122, 255, 0.18) 100%
    );
  }

  .result-icon {
    width: 40px;
    height: 40px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .result-icon svg {
    width: 40px;
    height: 40px;
  }

  .result-icon.avatar {
    width: 40px;
    height: 40px;
  }

  .avatar-circle {
    width: 40px;
    height: 40px;
    background: linear-gradient(180deg, #FFECD2 0%, #FCB69F 100%);
    border-radius: 50%;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .avatar-circle svg {
    width: 32px;
    height: 32px;
  }

  .result-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .result-title {
    font-size: 13px;
    font-weight: 500;
    color: #1d1d1f;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-subtitle {
    font-size: 12px;
    font-weight: 400;
    color: rgba(0, 0, 0, 0.5);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .result-badge {
    padding: 3px 8px;
    background: rgba(0, 0, 0, 0.06);
    border-radius: 4px;
    font-size: 12px;
    font-weight: 500;
    color: rgba(0, 0, 0, 0.6);
    font-family: "SF Mono", Monaco, "Cascadia Code", monospace;
  }

  .result-timestamp {
    font-size: 12px;
    font-weight: 400;
    color: rgba(0, 0, 0, 0.4);
    white-space: nowrap;
  }

  .result-type {
    font-size: 11px;
    font-weight: 500;
    color: rgba(0, 0, 0, 0.4);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  /* Loading indicator */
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
    color: rgba(0, 0, 0, 0.3);
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }

  /* No results state */
  .no-results {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px;
    text-align: center;
    color: rgba(0, 0, 0, 0.4);
  }

  .no-results-icon {
    width: 48px;
    height: 48px;
    margin-bottom: 12px;
    color: rgba(0, 0, 0, 0.2);
  }

  .no-results p {
    font-size: 14px;
    font-weight: 400;
    margin: 0;
  }

  /* Infinite scroll indicators */
  .loading-more {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 16px;
    color: rgba(0, 0, 0, 0.4);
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
    color: rgba(0, 0, 0, 0.3);
    font-size: 12px;
    border-top: 1px solid rgba(0, 0, 0, 0.06);
    margin-top: 8px;
  }

  /* Scrollbar styling */
  .results-list::-webkit-scrollbar {
    width: 8px;
  }

  .results-list::-webkit-scrollbar-track {
    background: transparent;
  }

  .results-list::-webkit-scrollbar-thumb {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 4px;
  }
</style>
