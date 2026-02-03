import { invoke } from '@tauri-apps/api/core';

// 履歴一覧の取得と表示
export async function loadHistory() {
  try {
    const recordings = await invoke('get_recordings');
    renderHistoryList(recordings);
  } catch (error) {
    console.error('履歴読み込みエラー:', error);
  }
}

// 履歴アイテムのレンダリング
function renderHistoryList(recordings) {
  const historyList = document.getElementById('historyList');

  if (!recordings || recordings.length === 0) {
    historyList.innerHTML = '<div class="no-history">履歴がありません</div>';
    return;
  }

  // 新しい順にソート
  recordings.sort((a, b) => new Date(b.recordedAt) - new Date(a.recordedAt));

  historyList.innerHTML = recordings.map(item => {
    const date = new Date(item.recordedAt);
    const dateStr = formatDate(date);
    const duration = formatDuration(item.durationSeconds);

    return `
      <div class="history-item" data-id="${item.id}">
        <div class="history-info">
          <div class="history-filename">${escapeHtml(item.filename)}</div>
          <div class="history-meta">
            <span class="history-date">${dateStr}</span>
            <span class="history-duration">${duration}</span>
            <span class="history-format">${item.format.toUpperCase()}</span>
          </div>
        </div>
        <div class="history-actions">
          <button class="btn-play" data-filepath="${escapeHtml(item.filepath)}" title="再生/一時停止">
            ▶️
          </button>
          <button class="btn-stop" data-filepath="${escapeHtml(item.filepath)}" title="停止">
            ⏹️
          </button>
          <button class="btn-delete" data-id="${item.id}" title="削除">
            🗑️
          </button>
        </div>
      </div>
    `;
  }).join('');

  // イベントリスナーを追加
  attachHistoryEventListeners();
}

// イベントリスナーを追加
function attachHistoryEventListeners() {
  // 再生ボタン
  document.querySelectorAll('.btn-play').forEach(btn => {
    btn.addEventListener('click', async (e) => {
      e.preventDefault();
      e.stopPropagation();
      
      // ボタン要素を取得（絵文字をクリックした場合でも親ボタンを取得）
      const button = e.currentTarget;
      const filepath = button.getAttribute('data-filepath');
      
      console.log('再生ボタンクリック:', filepath);
      
      const { playRecording } = await import('./player.js');
      await playRecording(filepath);
    });
  });

  // 停止ボタン
  document.querySelectorAll('.btn-stop').forEach(btn => {
    btn.addEventListener('click', async (e) => {
      e.preventDefault();
      e.stopPropagation();
      
      console.log('停止ボタンクリック');
      
      const { stopPlayback } = await import('./player.js');
      stopPlayback();
    });
  });

  // 削除ボタン
  document.querySelectorAll('.btn-delete').forEach(btn => {
    btn.addEventListener('click', async (e) => {
      e.preventDefault();
      e.stopPropagation();
      
      // ボタン要素を取得
      const button = e.currentTarget;
      const id = button.getAttribute('data-id');
      
      await deleteRecording(id);
    });
  });
}

// 録音の削除
async function deleteRecording(id) {
  if (!confirm('この録音ファイルをゴミ箱に移動しますか?')) {
    return;
  }

  try {
    await invoke('delete_recording', { id });
    await loadHistory(); // 履歴を再読み込み
  } catch (error) {
    console.error('削除エラー:', error);
    console.error('削除に失敗しました: ' + error);
  }
}

// 履歴をクリア
async function clearHistory() {
  if (!confirm('すべての履歴をクリアしますか?\n(ファイルは削除されません)')) {
    return;
  }

  try {
    const recordings = await invoke('get_recordings');
    for (const item of recordings) {
      await invoke('delete_recording', { id: item.id });
    }
    await loadHistory();
  } catch (error) {
    console.error('履歴クリアエラー:', error);
    console.error('履歴のクリアに失敗しました: ' + error);
  }
}

// 日時フォーマット
function formatDate(date) {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');

  return `${year}/${month}/${day} ${hours}:${minutes}`;
}

// 時間フォーマット
function formatDuration(seconds) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);

  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
  } else {
    return `${minutes}:${String(secs).padStart(2, '0')}`;
  }
}

// HTMLエスケープ
function escapeHtml(text) {
  const div = document.createElement('div');
  div.textContent = text;
  return div.innerHTML;
}

// 初期化
document.addEventListener('DOMContentLoaded', () => {
  // クリアボタン
  const clearBtn = document.getElementById('clearHistoryBtn');
  if (clearBtn) {
    clearBtn.addEventListener('click', clearHistory);
  }
});

export { deleteRecording, clearHistory };
