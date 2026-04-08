<script>
  import Dashboard from '$lib/components/Dashboard.svelte';
  import Review from '$lib/components/Review.svelte';
  import AddCard from '$lib/components/AddCard.svelte';
  import AdminPanel from '$lib/components/AdminPanel.svelte';
  import Stats from '$lib/components/Stats.svelte';
  import Settings from '$lib/components/Settings.svelte';

  let activeView = 'dashboard';
  let selectedProject = '';

  function handleStart(event) {
    selectedProject = event.detail.project;
    activeView = 'review';
  }

  function handleAdmin(event) {
    selectedProject = event.detail.project;
    activeView = 'admin';
  }

  function goHome() {
    activeView = 'dashboard';
  }

  function goAddCard() {
    activeView = 'addCard';
  }

  function goStats() {
    activeView = 'stats';
  }

  function goSettings() {
    activeView = 'settings';
  }
</script>

<div class="app-layout">
  <nav class="navbar">
    <h1 class="logo">Flazh.</h1>
    <div class="nav-links">
      <button class:active={activeView === 'dashboard'} on:click={goHome}>Projects</button>
      <button class:active={activeView === 'stats'} on:click={goStats}>📈 Stats</button>
      <button class:active={activeView === 'addCard'} on:click={goAddCard}>+ Add Card</button>
      <button class:active={activeView === 'settings'} on:click={goSettings} title="Settings">⚙️ Settings</button>
    </div>
  </nav>

  <main class="content">
    {#if activeView === 'dashboard'}
      <Dashboard on:start={handleStart} on:admin={handleAdmin} />
    {:else if activeView === 'review'}
      <Review project={selectedProject} on:home={goHome} on:back={goHome} />
    {:else if activeView === 'addCard'}
      <AddCard on:home={goHome} on:back={goHome} />
    {:else if activeView === 'admin'}
      <AdminPanel project={selectedProject} on:back={goHome} />
    {:else if activeView === 'stats'}
      <Stats on:back={goHome} />
    {:else if activeView === 'settings'}
      <Settings on:back={goHome} />
    {/if}
  </main>
</div>

<style>
  :global(#app) {
    height: 100vh;
    width: 100vw;
  }
  
  .app-layout {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
  }

  .navbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1.5rem 3rem;
    background: rgba(15, 17, 21, 0.7);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    border-bottom: 1px solid var(--card-border);
    position: sticky;
    top: 0;
    z-index: 100;
  }

  .logo {
    margin: 0;
    font-size: 2rem;
    background: var(--text-gradient);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    font-weight: 800;
    letter-spacing: -0.5px;
  }

  .nav-links {
    display: flex;
    gap: 1rem;
  }

  .nav-links button {
    background: transparent;
    border: none;
    color: var(--text-dim);
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    padding: 0.6rem 1.2rem;
    border-radius: 99px;
    transition: all 0.25s cubic-bezier(0.165, 0.84, 0.44, 1);
  }

  .nav-links button:hover {
    color: var(--text-color);
    background: rgba(255, 255, 255, 0.05);
  }
  
  .nav-links button.active {
    color: white;
    background: rgba(99, 102, 241, 0.2);
  }

  .content {
    flex: 1;
    padding: 2.5rem 3rem;
    overflow-y: auto;
    width: 100%;
    box-sizing: border-box;
  }
</style>
