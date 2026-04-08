<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import katex from 'katex';

  const dispatch = createEventDispatcher();

  let projects = [];
  let project = '';
  // Toggle for creating project from the dropdown
  let isNewProject = false;
  let newProject = '';
  
  let question = '';
  let answer = '';
  let tags = '';
  let submitting = false;
  let successMsg = '';

  onMount(async () => {
    try {
      projects = await invoke('get_projects');
      if (projects.length > 0) {
        project = projects[0];
      } else {
        isNewProject = true; // Force new if empty
      }
    } catch (e) {
      console.error(e);
    }
  });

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

  async function submitCard() {
    let finalProject = isNewProject ? newProject.trim() : project;
    if (!finalProject || !question || !answer) return;
    
    submitting = true;
    try {
      // Create project explicitly if it doesn't exist
      if (isNewProject) {
        await invoke('create_project', { name: finalProject });
        // Add to local state cleanly
        if (!projects.includes(finalProject)) {
           projects = [...projects, finalProject];
        }
        project = finalProject;
        isNewProject = false;
        newProject = '';
      }

      const tagArray = tags.split(',').map(t => t.trim()).filter(t => t);
      await invoke('add_card', {
        card: {
          project: finalProject,
          question,
          answer,
          tags: tagArray
        }
      });
      successMsg = 'Card added successfully!';
      setTimeout(() => successMsg = '', 3000);
      question = '';
      answer = '';
    } catch (e) {
      console.error(e);
      alert('Error adding card');
    }
    submitting = false;
  }
</script>

<div class="add-container in-anim">
  <h2>Add New Flashcard</h2>
  
  <div class="split-pane">
    <div class="editor pane">
      <div class="form-group">
        <label for="project">Project / Deck</label>
        
        {#if isNewProject}
          <div class="new-project-wrapper">
             <input type="text" bind:value={newProject} placeholder="Deck Name..." autofocus />
             {#if projects.length > 0}
               <button class="cancel-new-btn" on:click={() => isNewProject = false}>Cancel</button>
             {/if}
          </div>
        {:else}
          <select id="project" bind:value={project} on:change={(e) => {
             if (e.target.value === '__NEW__') {
                isNewProject = true;
                if (projects.length > 0) project = projects[0]; // Reset background selection safely
             }
          }}>
            {#each projects as p}
              <option value={p}>{p}</option>
            {/each}
            <option disabled>──────────</option>
            <option value="__NEW__">+ Create New Project...</option>
          </select>
        {/if}
      </div>

      <div class="form-group">
        <label for="question">Question (LaTeX allowed)</label>
        <textarea id="question" bind:value={question} rows="5" placeholder="Enter your question..."></textarea>
      </div>

      <div class="form-group">
        <label for="answer">Answer (LaTeX allowed)</label>
        <textarea id="answer" bind:value={answer} rows="5" placeholder="Enter the answer..."></textarea>
      </div>

      <div class="form-group">
        <label for="tags">Tags (comma separated)</label>
        <input id="tags" type="text" bind:value={tags} placeholder="e.g. algebra, hard" />
      </div>

      <button class="submit-btn" on:click={submitCard} disabled={submitting || (!isNewProject && !project) || (isNewProject && !newProject.trim()) || !question || !answer}>
        {submitting ? 'Saving...' : 'Save Card'}
      </button>

      {#if successMsg}
        <div class="success">{successMsg}</div>
      {/if}
    </div>

    <div class="preview pane">
      <h3>Live Preview</h3>
      <div class="preview-card">
        <div class="preview-q">
           {#if question}
             {@html renderMath(question)}
           {:else}
             <span class="placeholder">Question will appear here...</span>
           {/if}
        </div>
        {#if answer}
          <hr />
          <div class="preview-a">
             {@html renderMath(answer)}
          </div>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .add-container {
    width: 100%;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  h2 { margin-top: 0; margin-bottom: 2rem; color: var(--text-color); font-size: 2.2rem; font-weight: 700; letter-spacing: -0.5px; }
  
  .split-pane {
    display: flex;
    gap: 2rem;
    flex: 1;
    min-height: 0;
  }
  .pane {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }
  .editor {
    background: rgba(255,255,255,0.02);
    padding: 2.5rem;
    border-radius: 20px;
    border: 1px solid var(--card-border);
  }
  .form-group { margin-bottom: 1.5rem; display: flex; flex-direction: column; }
  label { margin-bottom: 0.8rem; color: var(--text-dim); font-weight: 600; font-size: 0.95rem; }
  
  input, textarea, select {
    background: rgba(0,0,0,0.2);
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 10px;
    color: var(--text-color);
    padding: 1rem;
    font-family: inherit;
    font-size: 1rem;
    transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);
    box-shadow: inset 0 2px 4px rgba(0,0,0,0.1);
    width: 100%;
    box-sizing: border-box;
  }
  
  select {
    appearance: none;
    -webkit-appearance: none;
    -moz-appearance: none;
    background-image: url("data:image/svg+xml;charset=UTF-8,%3csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%23f8fafc' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3e%3cpolyline points='6 9 12 15 18 9'%3e%3c/polyline%3e%3c/svg%3e");
    background-repeat: no-repeat;
    background-position: right 1rem center;
    background-size: 1.2rem;
    padding-right: 2.5rem;
    cursor: pointer;
  }

  select option {
    background-color: #16181d; /* same as var(--card-bg) but explicit */
    color: #f8fafc;
    padding: 0.5rem;
  }

  input:focus, textarea:focus, select:focus { 
    outline: none; 
    border-color: var(--text-main); 
    background: rgba(0,0,0,0.3);
    box-shadow: 0 0 0 2px rgba(99, 102, 241, 0.2), inset 0 2px 4px rgba(0,0,0,0.1);
  }

  /* Custom inner spacing wrapper */
  .new-project-wrapper {
    display: flex;
    gap: 1rem;
    align-items: center;
  }
  .new-project-wrapper input {
    flex: 1;
  }
  .cancel-new-btn {
    background: transparent;
    border: 1px solid var(--card-border);
    color: var(--text-dim);
    padding: 1rem 1.5rem;
    border-radius: 10px;
    cursor: pointer;
    font-weight: 600;
  }
  .cancel-new-btn:hover {
    color: white;
    background: rgba(255,255,255,0.05);
  }
  
  .submit-btn {
    background: var(--text-gradient);
    color: white;
    border: none;
    padding: 1.2rem;
    border-radius: 12px;
    font-size: 1.05rem;
    font-weight: 600;
    cursor: pointer;
    margin-top: 1rem;
    transition: all 0.3s cubic-bezier(0.165, 0.84, 0.44, 1);
    box-shadow: 0 10px 20px rgba(99, 102, 241, 0.2);
  }
  .submit-btn:disabled { opacity: 0.5; cursor: not-allowed; box-shadow: none; }
  .submit-btn:hover:not(:disabled) { transform: translateY(-3px); box-shadow: 0 15px 30px rgba(99, 102, 241, 0.3); }

  .success {
    margin-top: 1.5rem;
    color: #4ade80;
    background: rgba(74, 222, 128, 0.1);
    padding: 1rem;
    border-radius: 10px;
    text-align: center;
    border: 1px solid rgba(74, 222, 128, 0.3);
    font-weight: 500;
  }

  .preview { padding: 1rem 0; }
  .preview h3 { margin-top: 0; color: var(--text-dim); margin-bottom: 1.5rem; font-weight: 600;}
  .preview-card {
    background: rgba(22, 24, 29, 0.8);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    border-radius: 24px;
    padding: 3rem;
    min-height: 300px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
    font-size: 1.5rem;
    line-height: 1.6;
    border: 1px solid var(--card-border);
    box-shadow: 0 20px 50px rgba(0,0,0,0.5);
  }
  hr { width: 80%; border: none; border-top: 1px dashed rgba(255,255,255,0.1); margin: 2rem 0; }
  .placeholder { color: rgba(255,255,255,0.2); font-size: 1rem; font-style: italic; }

  .in-anim { animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1) forwards; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
</style>
