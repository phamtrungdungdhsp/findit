<script lang="ts">
  import { onMount } from 'svelte';
  // Note the "webviewWindow" namespace in v2
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';

  const appWindow = getCurrentWebviewWindow()

  onMount(async () => {
    // Show the window once Svelte is mounted
    await appWindow.show();
    
    // Optional: Focus the window so it pops to the front
    await appWindow.setFocus();
  });

  let searchQuery = $state("sm");
  let selectedIndex = $state(0);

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

  const results = [
    {
      id: 1,
      icon: "messages",
      title: "Send Message",
      subtitle: "Messages",
      badge: "sm",
      color: "#34C759"
    },
    {
      id: 2,
      icon: "settings",
      title: "Smooth images",
      subtitle: "System Settings",
      color: "#8E8E93"
    },
    {
      id: 3,
      icon: "folder",
      title: "Smith River shoot",
      subtitle: "Today, 9:32 AM • Documents",
      color: "#FFD60A"
    },
    {
      id: 4,
      icon: "contact",
      title: "Trev Smith",
      subtitle: "Where can I find the smaller tripod?",
      timestamp: "Yesterday",
      avatar: true
    },
    {
      id: 5,
      icon: "reminders",
      title: "Remove smudges in images",
      subtitle: "",
      color: "#007AFF"
    }
  ];

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, results.length - 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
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
          placeholder="Send Message to Recipients"
        />
        <!-- <span class="autocomplete-hint"> – Send Message to Recipients</span> -->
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
    <div class="results-list">
      {#each results as result, index}
        <button
          class="result-item"
          class:selected={index === selectedIndex}
          onclick={() => selectedIndex = index}
        >
          <div class="result-icon" class:avatar={result.avatar}>
            {#if result.icon === "messages"}
              <svg viewBox="0 0 32 32" style="background: {result.color}; border-radius: 8px;">
                <ellipse cx="16" cy="16" rx="10" ry="8" fill="white"/>
                <ellipse cx="10" cy="22" rx="3" ry="2.5" fill="white"/>
              </svg>
            {:else if result.icon === "settings"}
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
            {:else if result.icon === "folder"}
              <svg viewBox="0 0 32 32">
                <path d="M4 10c0-2 1-3 3-3h6l2 3h10c2 0 3 1 3 3v10c0 2-1 3-3 3H7c-2 0-3-1-3-3V10z" fill="#FFD60A"/>
                <path d="M4 13h24v10c0 2-1 3-3 3H7c-2 0-3-1-3-3V13z" fill="#FFCC00"/>
              </svg>
            {:else if result.icon === "contact"}
              <div class="avatar-circle">
                <svg viewBox="0 0 32 32">
                  <circle cx="16" cy="12" r="5" fill="#C7C7CC"/>
                  <path d="M8 26c0-4 4-7 8-7s8 3 8 7" fill="#C7C7CC"/>
                </svg>
              </div>
            {:else if result.icon === "reminders"}
              <svg viewBox="0 0 32 32" style="background: white; border-radius: 8px; border: 1px solid #E5E5EA;">
                <rect x="6" y="8" width="20" height="3" rx="1.5" fill="#007AFF"/>
                <rect x="6" y="14" width="20" height="3" rx="1.5" fill="#FF9500"/>
                <rect x="6" y="20" width="20" height="3" rx="1.5" fill="#34C759"/>
              </svg>
            {/if}
          </div>

          <div class="result-content">
            <span class="result-title">{result.title}</span>
            {#if result.subtitle}
              <span class="result-subtitle">{result.subtitle}</span>
            {/if}
          </div>

          {#if result.badge}
            <span class="result-badge">{result.badge}</span>
          {:else if result.timestamp}
            <span class="result-timestamp">{result.timestamp}</span>
          {/if}
        </button>
      {/each}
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
