<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import katex from 'katex';

  export let project = '';
  const dispatch = createEventDispatcher();

  let cards = [];
  let loading = true;

  // Edit Modal State
  let showEditModal = false;
  let editingId = null;
  let editQuestion = '';
  let editAnswer = '';
  let editTags = '';
  let saving = false;

  // Import State
  let importText = '';
  let importing = false;
  let importResult = '';

  onMount(loadCards);

  async function loadCards() {
    loading = true;
    try {
      cards = await invoke('get_cards_for_project', { project });
    } catch (e) {
      console.error(e);
    }
    loading = false;
  }

  function renderMath(text) {
    if (!text) return '';
    const blockRegex = /\$\$(.*?)\$\$/gs;
    const inlineRegex = /\\\((.*?)\\\)/gs;
    let html = text.replace(blockRegex, (match, math) => {
        try { return katex.renderToString(math, { displayMode: true, throwOnError: false }); } 
        catch (e) { return match; }
    });
    html = html.replace(inlineRegex, (match, math) => {
        try { return katex.renderToString(math, { displayMode: false, throwOnError: false }); } 
        catch (e) { return match; }
    });
    return html;
  }

  function openEdit(card) {
    editingId = card.id;
    editQuestion = card.question;
    editAnswer = card.answer;
    editTags = card.tags.join(', ');
    showEditModal = true;
  }

  async function saveEdit() {
    saving = true;
    try {
      const tagArray = editTags.split(',').map(t => t.trim()).filter(t => t);
      await invoke('update_card', {
        id: editingId,
        question: editQuestion,
        answer: editAnswer,
        tags: tagArray
      });
      showEditModal = false;
      await loadCards();
    } catch (e) {
      console.error(e);
      alert('Error updating card.');
    }
    saving = false;
  }

  async function deleteCard(id) {
    if (!confirm('Permanently delete this card?')) return;
    try {
      await invoke('delete_card', { id });
      await loadCards();
    } catch (e) {
      console.error(e);
      alert('Error deleting card.');
    }
  }

  async function processImport() {
    if (!importText.trim()) return;
    importing = true;
    importResult = '';
    
    try {
      const parsed = JSON.parse(importText);
      if (!Array.isArray(parsed)) throw new Error('Root must be a JSON array.');
      
      let count = 0;
      for (const item of parsed) {
        if (!item.question || !item.answer) {
          console.warn('Skipping item without question or answer.', item);
          continue;
        }
        
        let tags = item.tags;
        if (!tags || !Array.isArray(tags)) {
          tags = []; // Optional tags fallback
        }
        
        await invoke('add_card', {
          card: {
            project,
            question: item.question,
            answer: item.answer,
            tags
          }
        });
        count++;
      }
      importResult = `Successfully imported ${count} cards!`;
      importText = '';
      await loadCards();
    } catch (e) {
      console.error(e);
      importResult = `Error parsing JSON: ${e.message}`;
    }
    
    importing = false;
  }
</script>

<div class="admin-container in-anim">
  <div class="header">
    <button class="back-btn" on:click={() => dispatch('back')}>&larr; Dashboard</button>
    <h2>Managing Deck: <span class="highlight">{project}</span></h2>
  </div>

  <div class="panels">
    <!-- JSON Import Panel -->
    <div class="panel import-panel">
      <h3>Bulk Import JSON</h3>
      <p class="desc">Paste a JSON array of objects to instantly batch-create cards.</p>
      
      <div class="example-box">
        <strong>Example Format:</strong>
        <pre>{JSON.stringify([
  {
    "question": "Derivative of \\( \\sin(x) \\)?",
    "answer": "$$ \\cos(x) $$",
    "tags": ["calculus"] // Optional
  }
], null, 2)}</pre>
        <p class="note">Tags are strictly optional arrays. LaTeX equations are automatically preserved and cleanly parsed into Flashcards.</p>
      </div>

      <textarea bind:value={importText} rows="8" placeholder="Paste your JSON array here..."></textarea>
      
      <div class="import-actions">
        <button class="primary-btn" on:click={processImport} disabled={importing || !importText.trim()}>
          {importing ? 'Importing...' : 'Run Import'}
        </button>
        {#if importResult}
          <span class="status-msg {importResult.includes('Error') ? 'err' : 'ok'}">{importResult}</span>
        {/if}
      </div>
    </div>

    <!-- Cards List Panel -->
    <div class="panel list-panel">
      <h3>Current Cards ({cards.length})</h3>
      {#if loading}
        <p>Loading records...</p>
      {:else if cards.length === 0}
        <p class="empty">This deck currently has no flashcards.</p>
      {:else}
        <div class="card-list">
          {#each cards as card}
            <div class="admin-card">
              <div class="card-content">
                <div class="segment">
                  <span class="badge q-badge">Q</span>
                  <div class="math-viewer">{@html renderMath(card.question)}</div>
                </div>
                <hr />
                <div class="segment">
                  <span class="badge a-badge">A</span>
                  <div class="math-viewer">{@html renderMath(card.answer)}</div>
                </div>
              </div>
              <div class="card-actions">
                <button class="edit-btn" on:click={() => openEdit(card)}>Edit</button>
                <button class="del-btn" on:click={() => deleteCard(card.id)}>Delete</button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>

{#if showEditModal}
  <div class="modal-backdrop" on:click={() => showEditModal = false}>
    <div class="modal-content large-modal" on:click|stopPropagation>
      <h3>Edit Card</h3>
      
      <div class="split-edit">
        <div class="edit-form">
          <label>Question</label>
          <textarea rows="4" bind:value={editQuestion}></textarea>
          
          <label>Answer</label>
          <textarea rows="4" bind:value={editAnswer}></textarea>
          
          <label>Tags (Comma separated)</label>
          <input type="text" bind:value={editTags} />
        </div>
        
        <div class="edit-preview">
          <h4>Preview:</h4>
          <div class="preview-box">
             <div class="segment">
               <span class="badge q-badge">Q</span>
               <div class="math-viewer">{@html renderMath(editQuestion)}</div>
             </div>
             <hr />
             <div class="segment">
               <span class="badge a-badge">A</span>
               <div class="math-viewer">{@html renderMath(editAnswer)}</div>
             </div>
          </div>
        </div>
      </div>

      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showEditModal = false}>Cancel</button>
        <button class="confirm-btn" on:click={saveEdit} disabled={saving || !editQuestion || !editAnswer}>
          {saving ? 'Saving Update...' : 'Save Changes'}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .admin-container {
    width: 100%;
    max-width: 1200px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .header {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    margin-bottom: 2rem;
  }
  .header h2 { margin: 1rem 0 0 0; font-size: 2.2rem; color: var(--text-color); font-weight: 700; letter-spacing: -0.5px; }
  .highlight { background: var(--text-gradient); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }

  .back-btn {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid var(--card-border);
    color: var(--text-dim);
    padding: 0.5rem 1rem;
    border-radius: 99px;
    cursor: pointer;
    font-weight: 600;
    transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  .back-btn:hover { background: rgba(255,255,255,0.08); color: var(--text-color); }

  .panels {
    display: flex;
    gap: 2rem;
    align-items: flex-start;
  }
  
  .panel {
    background: rgba(255,255,255,0.02);
    border: 1px solid var(--card-border);
    border-radius: 20px;
    padding: 2rem;
    display: flex;
    flex-direction: column;
  }
  .import-panel { flex: 1; position: sticky; top: 1rem; }
  .list-panel { flex: 1.5; }

  h3 { color: var(--text-color); font-size: 1.4rem; margin-top: 0; margin-bottom: 0.5rem; }
  .desc { color: var(--text-dim); font-size: 0.95rem; margin-top: 0; margin-bottom: 1.5rem; line-height: 1.5; }

  .example-box {
    background: rgba(0,0,0,0.3);
    border: 1px solid rgba(255,255,255,0.05);
    border-radius: 12px;
    padding: 1rem;
    margin-bottom: 1.5rem;
  }
  .example-box strong { color: var(--text-dim); font-size: 0.85rem; text-transform: uppercase; letter-spacing: 1px; }
  pre { margin: 0.5rem 0; color: #a5b4fc; font-family: monospace; font-size: 0.9rem; overflow-x: auto; }
  .note { font-size: 0.85rem; color: #888; font-style: italic; margin-bottom: 0; }

  textarea {
    background: rgba(0,0,0,0.2);
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 10px;
    color: var(--text-color);
    padding: 1rem;
    font-family: monospace;
    font-size: 0.95rem;
    resize: vertical;
    transition: all 0.2s;
    width: 100%;
    box-sizing: border-box;
  }
  textarea:focus { outline: none; border-color: var(--text-main); background: rgba(0,0,0,0.3); }

  .import-actions { margin-top: 1.5rem; display: flex; align-items: center; gap: 1rem; }
  .primary-btn {
    background: var(--text-gradient);
    color: white;
    border: none;
    padding: 0.8rem 1.5rem;
    border-radius: 12px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    box-shadow: 0 5px 15px rgba(99, 102, 241, 0.2);
    transition: all 0.2s;
  }
  .primary-btn:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3); }
  .primary-btn:disabled { opacity: 0.5; cursor: not-allowed; box-shadow: none; }
  .status-msg { font-size: 0.95rem; font-weight: 500; }
  .ok { color: #4ade80; }
  .err { color: #ef4444; }

  .card-list { display: flex; flex-direction: column; gap: 1rem; }
  .admin-card {
    background: var(--card-bg);
    border: 1px solid rgba(255,255,255,0.05);
    border-radius: 16px;
    padding: 1.5rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1.5rem;
    transition: transform 0.2s;
  }
  .admin-card:hover { transform: translateX(4px); border-color: rgba(99, 102, 241, 0.3); }

  .card-content { flex: 1; display: flex; flex-direction: column; gap: 0.8rem; }
  .segment { display: flex; gap: 1rem; align-items: center; }
  .badge { font-size: 0.75rem; font-weight: 800; padding: 0.2rem 0.5rem; border-radius: 6px; }
  .q-badge { background: rgba(99, 102, 241, 0.2); color: #818cf8; }
  .a-badge { background: rgba(16, 185, 129, 0.2); color: #34d399; }
  .math-viewer { font-size: 1.1rem; line-height: 1.4; overflow-x: auto; }
  
  hr { width: 100%; border: none; border-top: 1px dashed rgba(255,255,255,0.1); margin: 0; }

  .card-actions { display: flex; flex-direction: column; gap: 0.5rem; }
  .card-actions button {
    background: transparent;
    border: 1px solid var(--card-border);
    padding: 0.5rem 1rem;
    border-radius: 8px;
    color: var(--text-color);
    font-size: 0.9rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
  }
  .edit-btn:hover { background: rgba(255,255,255,0.1); border-color: white; }
  .del-btn { color: #fca5a5!important; }
  .del-btn:hover { background: rgba(239, 68, 68, 0.1); border-color: #ef4444; color: #ef4444!important; }


  /* Modals */
  .modal-backdrop {
    position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0,0,0,0.6);
    backdrop-filter: blur(5px); display: flex; justify-content: center; align-items: center; z-index: 1000;
  }
  .modal-content {
    background: var(--card-bg); border: 1px solid var(--card-border); padding: 2.5rem;
    border-radius: 20px; box-shadow: 0 25px 50px rgba(0,0,0,0.5);
  }
  .large-modal { width: 90%; max-width: 900px; }

  .split-edit { display: flex; gap: 2rem; margin-top: 1.5rem; margin-bottom: 2rem; }
  .edit-form { flex: 1; display: flex; flex-direction: column; gap: 1rem; }
  .edit-preview { flex: 1; border-left: 1px solid var(--card-border); padding-left: 2rem; }
  .edit-form label { color: var(--text-dim); font-size: 0.9rem; font-weight: 600; }
  
  .edit-form input, .edit-form textarea {
    background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.1); border-radius: 10px;
    color: white; padding: 0.8rem; font-family: inherit; font-size: 1rem; width: 100%; box-sizing: border-box;
  }
  .edit-preview h4 { margin-top: 0; color: var(--text-dim); }
  .preview-box { background: rgba(0,0,0,0.2); padding: 1.5rem; border-radius: 12px; border: 1px solid rgba(255,255,255,0.05); display: flex; flex-direction: column; gap: 1rem;}

  .modal-actions { display: flex; justify-content: flex-end; gap: 1rem; }
  .modal-actions button { padding: 0.8rem 1.5rem; border-radius: 10px; font-weight: 600; cursor: pointer; border: none; }
  .cancel-btn { background: transparent; color: var(--text-dim); }
  .cancel-btn:hover { color: white; background: rgba(255,255,255,0.05); }
  .confirm-btn { background: var(--text-gradient); color: white; }
  .confirm-btn:hover:not(:disabled) { box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3); }

  .empty { color: var(--text-dim); font-style: italic; }
  .in-anim { animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1) forwards; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
</style>
