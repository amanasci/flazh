<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  const dispatch = createEventDispatcher();
  let stats = null;
  let loading = true;

  onMount(async () => {
    try {
      stats = await invoke('get_global_stats');
    } catch(e) {
      console.error(e);
    }
    loading = false;
  });

  function getBarHeight(count, maxCount) {
    if (maxCount === 0) return 0;
    return Math.max((count / maxCount) * 100, 5); // 5% minimum if it exists
  }
</script>

<div class="stats-container in-anim">
  <div class="header">
    <button class="back-btn" on:click={() => dispatch('back')}>&larr; Dashboard</button>
    <h2>Global <span class="highlight">Analytics</span></h2>
    <p class="desc">A macroscopic look into your retention mastery and daily habits.</p>
  </div>

  {#if loading}
     <p class="loading">Crunching metadata algorithms...</p>
  {:else if !stats}
     <p class="loading">Failed to load statistics.</p>
  {:else}
     <div class="grid">
        <!-- Overview Cards -->
        <div class="stat-card">
           <h4>Total Cards</h4>
           <div class="big-num">{stats.total_cards}</div>
        </div>
        <div class="stat-card">
           <h4>Queue Due Now</h4>
           <div class="big-num due">{stats.due_cards}</div>
        </div>
        <div class="stat-card">
           <h4>Learning</h4>
           <div class="big-num learning">{stats.learning_cards}</div>
           <p class="sub">Currently maturing arrays.</p>
        </div>
        <div class="stat-card">
           <h4>Mastered</h4>
           <div class="big-num mastered">{stats.mastered_cards}</div>
           <p class="sub">High ease thresholds.</p>
        </div>

        <!-- History Heatmap / Graph -->
        <div class="stat-wide">
           <h3>Review Activity Limit(30 Days)</h3>
           {#if stats.days_reviewed.length === 0}
              <p class="sub">You haven't completed any reviews yet. Go hit the books!</p>
           {:else}
              {@const maxReviews = Math.max(...stats.days_reviewed.map(d => d.count), 1)}
              <div class="chart">
                {#each stats.days_reviewed as log}
                  <div class="bar-wrapper" title="{log.count} reviews on {log.day}">
                     <div class="bar" style="height: {getBarHeight(log.count, maxReviews)}%;"></div>
                     <span class="day-label">{log.day.substring(8,10)}/{log.day.substring(5,7)}</span>
                  </div>
                {/each}
              </div>
           {/if}
        </div>
     </div>
  {/if}
</div>

<style>
  .stats-container {
    max-width: 1000px;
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

  .grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1.5rem;
  }

  .stat-card {
    background: rgba(255,255,255,0.02);
    border: 1px solid var(--card-border);
    border-radius: 20px;
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    justify-content: center;
    transition: transform 0.2s;
  }
  .stat-card:hover { transform: translateY(-4px); border-color: rgba(99, 102, 241, 0.2); }
  .stat-card h4 { margin: 0; color: var(--text-dim); font-size: 1.05rem; font-weight: 600; }
  .big-num { font-size: 3rem; font-weight: 800; color: white; line-height: 1.2; margin-top: 0.5rem; }
  .sub { margin: 0; color: #666; font-size: 0.8rem; margin-top: 0.5rem; font-weight: 500;}

  .due { color: #f87171; }
  .learning { color: #60a5fa; }
  .mastered { color: #34d399; }

  .stat-wide {
    grid-column: span 4;
    background: rgba(255,255,255,0.02);
    border: 1px solid var(--card-border);
    border-radius: 20px;
    padding: 2rem;
    margin-top: 1rem;
  }
  .stat-wide h3 { margin-top: 0; margin-bottom: 1.5rem; color: var(--text-color); font-size: 1.4rem; }

  .chart {
    display: flex;
    align-items: flex-end;
    gap: 0.8rem;
    height: 200px;
    padding-bottom: 2rem;
    border-bottom: 1px solid rgba(255,255,255,0.1);
    position: relative;
    overflow-x: auto;
  }

  .bar-wrapper {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    height: 100%;
    min-width: 40px;
    position: relative;
  }

  .bar {
    width: 100%;
    background: linear-gradient(135deg, #818cf8 0%, #c084fc 100%);
    border-radius: 6px 6px 0 0;
    transition: height 0.5s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  .bar:hover { filter: brightness(1.2); }

  .day-label {
    position: absolute;
    bottom: -1.8rem;
    font-size: 0.75rem;
    color: var(--text-dim);
    font-weight: 600;
  }

  .loading { color: var(--text-dim); font-size: 1.1rem; }
  .in-anim { animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1) forwards; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
</style>
