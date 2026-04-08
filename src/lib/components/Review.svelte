<script>
  import { onMount, createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import katex from 'katex';

  export let project;
  const dispatch = createEventDispatcher();

  let dueCards = [];
  let currentIndex = 0;
  let showAnswer = false;
  let errorMsg = '';
  let nextDueTime = null;
  let isForceReview = false;

  onMount(async () => {
    try {
      dueCards = await invoke('get_due_cards', { project });
      if (dueCards.length === 0) {
        nextDueTime = await invoke('get_next_due_time', { project });
      }
    } catch (e) {
      errorMsg = e.toString();
    }
  });

  function formatTime(unixTime) {
    if (!unixTime) return "the future (no cards scheduled)";
    const date = new Date(unixTime * 1000);
    const now = new Date();
    const diffDays = Math.round((date - now) / (1000 * 60 * 60 * 24));
    if (diffDays === 0) return `today at ${date.toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}`;
    if (diffDays === 1) return `tomorrow at ${date.toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}`;
    return date.toLocaleString([], {month: 'short', day: 'numeric', hour: '2-digit', minute:'2-digit'});
  }

  async function forceReview() {
    try {
      const allCards = await invoke('get_cards_for_project', { project });
      if (allCards.length > 0) {
        dueCards = allCards;
        currentIndex = 0;
        isForceReview = true;
      } else {
        errorMsg = "There are no flashcards in this deck to force review!";
      }
    } catch (e) {
      errorMsg = e.toString();
    }
  }

  $: currentCard = dueCards[currentIndex];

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

  async function handleGrade(grade) {
    if (!currentCard) return;
    try {
      await invoke('grade_card', { id: currentCard.id, grade });
      nextCard();
    } catch (e) {
      errorMsg = e.toString();
    }
  }

  function nextCard() {
    showAnswer = false;
    currentIndex++;
  }

  function onKeyDown(e) {
    if (!currentCard) return;
    if (e.key === ' ' || e.code === 'Space') {
      e.preventDefault();
      showAnswer = true;
    } else if (e.key === 'n' || e.key === 'N') {
      e.preventDefault();
      nextCard();
    } else if (showAnswer) {
      if (['1', '2', '3', '4'].includes(e.key)) {
        e.preventDefault();
        handleGrade(parseInt(e.key));
      }
    }
  }

  function goHome() {
    dispatch('home');
  }
</script>

<svelte:window on:keydown={onKeyDown} />

<div class="container in-anim">
  <div class="header">
    <button class="back-btn" on:click={goHome}>&larr; Back</button>
    <div class="title-group">
      <h3>{project} {isForceReview ? '(Force Review)' : ''}</h3>
      <div class="stats">Remaining: {dueCards.length - currentIndex > 0 ? dueCards.length - currentIndex : 0}</div>
    </div>
  </div>

  {#if errorMsg}
    <div class="error">{errorMsg}</div>
  {:else if currentCard}
    <div class="card-container">
      <div class="card">
        <div class="question">{@html renderMath(currentCard.question)}</div>
        {#if showAnswer}
           <hr />
           <div class="answer in-anim">{@html renderMath(currentCard.answer)}</div>
        {/if}
      </div>

      <div class="controls">
        {#if !showAnswer}
           <div class="hint">Press <kbd>Space</kbd> to reveal answer</div>
        {:else}
           <div class="grading in-anim">
             <button on:click={() => handleGrade(1)}>1 - Again</button>
             <button on:click={() => handleGrade(2)}>2 - Hard</button>
             <button on:click={() => handleGrade(3)}>3 - Good</button>
             <button on:click={() => handleGrade(4)}>4 - Easy</button>
           </div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="empty-state in-anim">
      <h2>You're all caught up!</h2>
      <p>Amazing job. No more cards due right now.</p>
      {#if nextDueTime}
        <p class="next-due">Next card drops <span class="time-highlight">{formatTime(nextDueTime)}</span>.</p>
      {/if}
      <div class="action-buttons">
         <button class="primary-btn" on:click={goHome}>Return Home</button>
         <button class="ghost-btn" on:click={forceReview}>Force Review (Ignore Times)</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .container {
    width: 100%;
    max-width: 800px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    position: relative;
    height: 100%;
  }
  .header {
    width: 100%;
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 2rem;
  }
  .back-btn {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid var(--card-border);
    color: var(--text-dim);
    font-size: 0.95rem;
    cursor: pointer;
    font-weight: 600;
    padding: 0.5rem 1rem;
    border-radius: 99px;
    transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  .back-btn:hover { background: rgba(255,255,255,0.08); color: var(--text-color); }
  .title-group {
    display: flex;
    align-items: center;
    gap: 1rem;
  }
  h3 { 
    margin: 0; 
    font-size: 1.5rem;
    font-weight: 700;
    background: var(--text-gradient);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
  }
  .stats {
    font-size: 0.9rem;
    color: #818cf8;
    font-weight: bold;
    background-color: rgba(99, 102, 241, 0.15);
    border: 1px solid rgba(99, 102, 241, 0.2);
    padding: 0.3rem 0.8rem;
    border-radius: 20px;
  }
  .card-container { display: flex; flex-direction: column; align-items: center; width: 100%; flex: 1; }
  .card {
    background: rgba(22, 24, 29, 0.8);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    border: 1px solid var(--card-border);
    box-shadow: 0 20px 50px rgba(0,0,0,0.5);
    width: 100%;
    min-height: 300px;
    border-radius: 24px;
    padding: 4rem;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
    font-size: 1.5rem;
    line-height: 1.6;
    margin-bottom: 2rem;
  }
  hr { width: 80%; border: none; border-top: 1px dashed rgba(255,255,255,0.1); margin: 2rem 0; }
  .controls { height: 60px; display: flex; justify-content: center; align-items: center; width: 100%; }
  .grading { display: flex; gap: 1rem; flex-wrap: wrap; justify-content: center; }
  .grading button {
    background: rgba(255, 255, 255, 0.03); 
    border: 1px solid var(--card-border); 
    color: var(--text-color);
    padding: 0.8rem 1.5rem; 
    border-radius: 12px; 
    font-size: 1rem; 
    font-weight: 600; 
    cursor: pointer; 
    transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);
  }
  .grading button:nth-child(1):hover { background: var(--btn-danger); border-color: var(--btn-danger); color: white; transform: translateY(-2px); box-shadow: 0 10px 20px rgba(239, 68, 68, 0.3); }
  .grading button:nth-child(2):hover { background: var(--btn-warning); border-color: var(--btn-warning); color: white; transform: translateY(-2px); box-shadow: 0 10px 20px rgba(245, 158, 11, 0.3); }
  .grading button:nth-child(3):hover { background: var(--btn-success); border-color: var(--btn-success); color: white; transform: translateY(-2px); box-shadow: 0 10px 20px rgba(16, 185, 129, 0.3); }
  .grading button:nth-child(4):hover { background: var(--text-main); border-color: var(--text-main); color: white; transform: translateY(-2px); box-shadow: 0 10px 20px rgba(99, 102, 241, 0.3); }
  .hint { color: #888; font-size: 0.95rem; letter-spacing: 0.5px; }
  kbd { background-color: rgba(255,255,255,0.05); padding: 0.3rem 0.6rem; border-radius: 6px; border-bottom: 2px solid rgba(0,0,0,0.3); font-family: inherit; font-size: 0.9rem;}
  .empty-state { flex: 1; display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center; }
  .empty-state h2 { font-size: 2.2rem; font-weight: 700; margin-bottom: 0.5rem; }
  .next-due { margin-top: 0.2rem; font-size: 1.1rem; color: #aaa; }
  .time-highlight { color: #818cf8; font-weight: 600; }
  
  .action-buttons { display: flex; gap: 1rem; margin-top: 1.5rem; }
  
  .primary-btn { background: var(--text-gradient); color: white; border: none; border-radius: 12px; padding: 0.8rem 1.8rem; font-size: 1rem; font-weight: 600; cursor: pointer; transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1); box-shadow: 0 10px 20px rgba(99, 102, 241, 0.2); }
  .primary-btn:hover { background: var(--btn-hover); transform: translateY(-3px); box-shadow: 0 15px 30px rgba(99, 102, 241, 0.3); }

  .ghost-btn { background: rgba(255,255,255,0.03); color: var(--text-dim); border: 1px solid var(--card-border); border-radius: 12px; padding: 0.8rem 1.8rem; font-size: 1rem; font-weight: 600; cursor: pointer; transition: all 0.2s cubic-bezier(0.165, 0.84, 0.44, 1); }
  .ghost-btn:hover { background: rgba(255,255,255,0.08); color: white; transform: translateY(-3px); }
  .error { color: #ff6b6b; background: rgba(255,107,107,0.1); padding: 1rem; border-radius: 12px; border: 1px solid rgba(255,107,107,0.3); }
  .in-anim { animation: fadeIn 0.4s cubic-bezier(0.165, 0.84, 0.44, 1) forwards; }
  @keyframes fadeIn { from { opacity: 0; transform: translateY(15px); } to { opacity: 1; transform: translateY(0); } }
</style>
