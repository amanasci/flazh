<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  const dispatch = createEventDispatcher();
  let projects = [];
  let loading = true;

  // Modal State
  let showCreateModal = false;
  let newProjectName = '';
  let creating = false;

  let showDeleteModal = false;
  let projectToDelete = '';
  let deleting = false;

  async function loadProjects() {
    loading = true;
    try {
      projects = await invoke('get_projects');
    } catch (e) {
      console.error(e);
    }
    loading = false;
  }

  onMount(loadProjects);

  function selectProject(project) {
    dispatch('start', { project });
  }

  // Create Project
  function openCreateModal() {
    newProjectName = '';
    showCreateModal = true;
  }

  async function handleCreateProject() {
    if (!newProjectName.trim()) return;
    creating = true;
    try {
      await invoke('create_project', { name: newProjectName.trim() });
      await loadProjects();
      showCreateModal = false;
    } catch (e) {
      console.error(e);
      alert('Error creating project');
    }
    creating = false;
  }

  function openAdmin(e, project) {
    e.stopPropagation();
    dispatch('admin', { project });
  }

  // Delete Project
  function openDeleteModal(e, project) {
    e.stopPropagation(); // Prevent launching review
    projectToDelete = project;
    showDeleteModal = true;
  }

  async function handleDeleteProject() {
    deleting = true;
    try {
      await invoke('delete_project', { name: projectToDelete });
      await loadProjects();
      showDeleteModal = false;
    } catch (e) {
      console.error(e);
      alert('Error deleting project');
    }
    deleting = false;
  }
</script>

<div class="dashboard">
  <div class="header-row">
    <h2>Your Decks</h2>
    <button class="new-btn" on:click={openCreateModal}>+ New Deck</button>
  </div>
  
  {#if loading}
    <p>Loading projects...</p>
  {:else if projects.length === 0}
    <p class="empty">No projects found. Create a deck to start!</p>
  {:else}
    <div class="grid">
      {#each projects as project}
        <div class="project-card" on:click={() => selectProject(project)}>
          <div class="card-controls">
            <button class="edit-deck-btn" on:click={(e) => openAdmin(e, project)} title="Manage Deck">⚙️ Manage</button>
            <button class="delete-btn" on:click={(e) => openDeleteModal(e, project)} title="Delete Project">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"></polyline><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path></svg>
            </button>
          </div>
          
          <h3>{project}</h3>
          <span class="action">Review Due Cards &rarr;</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

{#if showCreateModal}
  <div class="modal-backdrop" on:click={() => showCreateModal = false}>
    <div class="modal-content" on:click|stopPropagation>
      <h3>Create New Deck</h3>
      <input type="text" bind:value={newProjectName} placeholder="Project Name..." autofocus />
      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showCreateModal = false}>Cancel</button>
        <button class="confirm-btn" on:click={handleCreateProject} disabled={creating || !newProjectName.trim()}>
          {creating ? 'Creating...' : 'Create Project'}
        </button>
      </div>
    </div>
  </div>
{/if}

{#if showDeleteModal}
  <div class="modal-backdrop" on:click={() => showDeleteModal = false}>
    <div class="modal-content danger-modal" on:click|stopPropagation>
      <h3>Delete "{projectToDelete}"?</h3>
      <p>This will permanently delete the project and <strong>all</strong> of its associated flashcards. This action cannot be undone.</p>
      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showDeleteModal = false}>Cancel</button>
        <button class="danger-btn" on:click={handleDeleteProject} disabled={deleting}>
          {deleting ? 'Deleting...' : 'Delete Permanently'}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .dashboard {
    width: 100%;
    max-width: 900px;
    margin: 0 auto;
    animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  
  .header-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 2.5rem;
  }
  
  h2 {
    color: var(--text-color);
    margin: 0;
    font-size: 2.5rem;
    font-weight: 800;
    letter-spacing: -0.5px;
  }

  .new-btn {
    background: rgba(99, 102, 241, 0.1);
    color: #818cf8;
    border: 1px solid rgba(99, 102, 241, 0.3);
    padding: 0.8rem 1.2rem;
    border-radius: 12px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  .new-btn:hover {
    background: var(--text-gradient);
    color: white;
    box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 1.5rem;
  }
  
  .project-card {
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    border-radius: 16px;
    padding: 2.5rem 2rem;
    text-align: left;
    cursor: pointer;
    transition: all 0.3s cubic-bezier(0.165, 0.84, 0.44, 1);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    min-height: 160px;
    position: relative;
    overflow: hidden;
  }
  .project-card::before {
    content: '';
    position: absolute;
    top: 0; left: 0; right: 0;
    height: 4px;
    background: var(--text-gradient);
    opacity: 0;
    transition: opacity 0.3s ease;
  }
  .project-card:hover {
    transform: translateY(-6px);
    box-shadow: 0 20px 40px rgba(0,0,0,0.4);
    border-color: rgba(99, 102, 241, 0.3);
  }
  .project-card:hover::before {
    opacity: 1;
  }
  .project-card h3 {
    margin: 0 0 1rem 0;
    font-size: 1.6rem;
    color: var(--text-color);
    font-weight: 700;
    letter-spacing: -0.5px;
  }
  .action {
    color: var(--text-main);
    font-size: 1rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    transition: transform 0.2s;
  }
  .project-card:hover .action {
    transform: translateX(4px);
  }

  .card-controls {
    position: absolute;
    top: 1rem;
    right: 1rem;
    display: flex;
    gap: 0.5rem;
    opacity: 0;
    transition: opacity 0.2s;
  }
  .project-card:hover .card-controls {
    opacity: 1;
  }

  .edit-deck-btn {
    background: transparent;
    border: 1px solid var(--card-border);
    color: var(--text-dim);
    cursor: pointer;
    padding: 0.4rem 0.8rem;
    border-radius: 8px;
    font-size: 0.85rem;
    font-weight: 600;
    transition: all 0.2s;
  }
  .edit-deck-btn:hover {
    color: white;
    background: rgba(255,255,255,0.05);
  }

  .delete-btn {
    background: transparent;
    border: none;
    color: var(--text-dim);
    cursor: pointer;
    padding: 0.4rem;
    border-radius: 8px;
    transition: all 0.2s;
  }
  .delete-btn:hover {
    color: #ef4444;
    background: rgba(239, 68, 68, 0.1);
  }
  
  .empty {
    color: var(--text-dim);
    font-size: 1.2rem;
    font-style: italic;
    background: rgba(255,255,255,0.02);
    padding: 2rem;
    border-radius: 16px;
    border: 1px dashed rgba(255,255,255,0.1);
  }

  /* Modals */
  .modal-backdrop {
    position: fixed;
    top: 0; left: 0; right: 0; bottom: 0;
    background: rgba(0,0,0,0.6);
    backdrop-filter: blur(5px);
    -webkit-backdrop-filter: blur(5px);
    display: flex;
    justify-content: center;
    align-items: center;
    z-index: 1000;
    animation: fadeIn 0.2s ease;
  }
  .modal-content {
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    padding: 2.5rem;
    border-radius: 20px;
    width: 90%;
    max-width: 450px;
    box-shadow: 0 25px 50px rgba(0,0,0,0.5);
  }
  .modal-content h3 {
    margin-top: 0;
    font-size: 1.5rem;
  }
  .danger-modal h3 {
    color: #ef4444;
  }
  .danger-modal p {
    color: var(--text-dim);
    line-height: 1.5;
    margin-bottom: 2rem;
  }
  .modal-content input {
    width: 100%;
    background: rgba(0,0,0,0.2);
    border: 1px solid rgba(255,255,255,0.1);
    color: white;
    padding: 1rem;
    border-radius: 10px;
    border-color: rgba(99, 102, 241, 0.5);
    margin-bottom: 2rem;
    box-sizing: border-box;
    font-family: inherit;
    font-size: 1rem;
  }
  .modal-content input:focus {
    outline: none;
    border-color: var(--text-main);
  }
  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 1rem;
  }
  .modal-actions button {
    padding: 0.8rem 1.5rem;
    border-radius: 10px;
    font-weight: 600;
    cursor: pointer;
    border: none;
    transition: all 0.2s;
    font-size: 0.95rem;
  }
  .cancel-btn {
    background: transparent;
    color: var(--text-dim);
  }
  .cancel-btn:hover {
    color: white;
    background: rgba(255,255,255,0.05);
  }
  .confirm-btn {
    background: var(--text-gradient);
    color: white;
  }
  .confirm-btn:hover:not(:disabled) {
    box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3);
  }
  .danger-btn {
    background: #ef4444;
    color: white;
  }
  .danger-btn:hover:not(:disabled) {
    background: #dc2626;
    box-shadow: 0 10px 20px rgba(239, 68, 68, 0.3);
  }
  .confirm-btn:disabled, .danger-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(15px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
