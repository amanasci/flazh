<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  const dispatch = createEventDispatcher();
  
  let settings = {
    initial_ease: 2.5,
    lapse_interval: 1,
    graduation_interval: 6,
    easy_bonus: 1.3
  };

  let saving = false;
  let saveMsg = '';

  onMount(async () => {
    try {
      settings = await invoke('get_settings');
    } catch(e) {
      console.error(e);
    }
  });

  async function saveSettings() {
    saving = true;
    try {
      await invoke('update_settings', { settings });
      saveMsg = 'Settings saved successfully!';
      setTimeout(() => saveMsg = '', 3000);
    } catch(e) {
      console.error(e);
      saveMsg = 'Failed to save settings.';
    }
    saving = false;
  }
</script>

<div class="settings-container in-anim">
  <div class="header">
    <button class="back-btn" on:click={() => dispatch('back')}>&larr; Dashboard</button>
    <h2>Spaced Repetition <span class="highlight">Settings</span></h2>
    <p class="desc">Configure the actual mathematics determining when cards re-appear in your queue. (SM-2 Algorithm)</p>
  </div>

  <div class="panel">
    
    <div class="setting-group">
      <div class="label-box">
        <label>Starting Ease Factor (Multiplier)</label>
        <span class="tooltip">Determines how aggressively a card's interval scales upwards on perfect reviews (Default: 2.5). Higher = Card gets pushed out much further.</span>
      </div>
      <input type="number" step="0.1" min="1.3" bind:value={settings.initial_ease} />
    </div>

    <div class="setting-group">
      <div class="label-box">
        <label>Lapse Interval (Days)</label>
        <span class="tooltip">When you fail a card (hit "Again"), this is the immediate punishment penalty interval applied before you see it next. (Default: 1 Day)</span>
      </div>
      <input type="number" step="1" min="1" bind:value={settings.lapse_interval} />
    </div>

    <div class="setting-group">
      <div class="label-box">
        <label>Graduation Interval (Days)</label>
        <span class="tooltip">The baseline internal delay given the very first time you memorize a brand new card. (Default: 6 Days).</span>
      </div>
      <input type="number" step="1" min="1" bind:value={settings.graduation_interval} />
    </div>

    <div class="setting-group">
      <div class="label-box">
        <label>Minimum Ease / Easy Bonus</label>
        <span class="tooltip">The strict minimum absolute floor an ease-multiplier can drop to after consecutive failures (Default: 1.3).</span>
      </div>
      <input type="number" step="0.1" min="1.0" bind:value={settings.easy_bonus} />
    </div>

    <div class="actions">
       <button class="save-btn" on:click={saveSettings} disabled={saving}>
          {saving ? 'Applying Math...' : 'Save Configuration'}
       </button>
       {#if saveMsg}
         <span class="status-msg {saveMsg.includes('Failed') ? 'err' : 'ok'}">{saveMsg}</span>
       {/if}
    </div>

  </div>
</div>

<style>
  .settings-container {
    max-width: 800px;
    margin: 0 auto;
    width: 100%;
  }

  .header { margin-bottom: 2rem; }
  .header h2 { margin: 1rem 0 0.5rem 0; font-size: 2.2rem; color: var(--text-color); font-weight: 700; letter-spacing: -0.5px;}
  .highlight { background: var(--text-gradient); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }
  .desc { color: var(--text-dim); margin-top: 0; line-height: 1.4; }

  .back-btn {
    background: rgba(255, 255, 255, 0.03); border: 1px solid var(--card-border); color: var(--text-dim);
    padding: 0.5rem 1rem; border-radius: 99px; cursor: pointer; font-weight: 600;
  }
  .back-btn:hover { background: rgba(255,255,255,0.08); color: white; }

  .panel {
    background: rgba(255,255,255,0.02);
    border: 1px solid var(--card-border);
    border-radius: 20px;
    padding: 2.5rem;
    display: flex;
    flex-direction: column;
    gap: 2rem;
  }

  .setting-group {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding-bottom: 1.5rem;
    border-bottom: 1px dashed rgba(255,255,255,0.08);
  }
  .setting-group:last-of-type { border-bottom: none; padding-bottom: 0; }

  .label-box { flex: 1; display: flex; flex-direction: column; gap: 0.4rem; padding-right: 2rem; }
  label { font-weight: 600; color: var(--text-color); font-size: 1.1rem; }
  .tooltip { font-size: 0.85rem; color: #888; line-height: 1.5;}

  input {
    width: 120px;
    background: rgba(0,0,0,0.3);
    border: 1px solid rgba(255,255,255,0.1);
    border-radius: 10px;
    color: white;
    padding: 0.8rem;
    font-size: 1.1rem;
    font-family: inherit;
    text-align: center;
    box-shadow: inset 0 2px 4px rgba(0,0,0,0.2);
  }
  input:focus { outline: none; border-color: var(--text-main); background: rgba(0,0,0,0.5); }

  .actions { display: flex; align-items: center; gap: 1.5rem; margin-top: 1rem; }
  .save-btn {
    background: var(--text-gradient);
    color: white;
    border: none;
    padding: 1rem 2rem;
    border-radius: 12px;
    font-size: 1.05rem;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 5px 15px rgba(99, 102, 241, 0.2);
    transition: all 0.2s;
  }
  .save-btn:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3); }
  .save-btn:disabled { opacity: 0.5; }

  .status-msg { font-weight: 600; }
  .ok { color: #4ade80; }
  .err { color: #ef4444; }

  .in-anim { animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1) forwards; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
</style>
