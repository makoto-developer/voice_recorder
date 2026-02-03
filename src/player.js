import { convertFileSrc, invoke } from '@tauri-apps/api/core';

// 再生状態
const playerState = {
  isPlaying: false,
  isPaused: false,
  currentFilepath: null,
  waveformData: [],
};

// オーディオ要素（遅延初期化）
let audioElement = null;
let waveformCanvas = null;
let waveformContainer = null;

// DOM要素を初期化
function initializeElements() {
  if (!audioElement) {
    audioElement = document.getElementById('audioPlayer');
    waveformCanvas = document.getElementById('waveform');
    waveformContainer = document.querySelector('.waveform-container');
    
    if (!audioElement || !waveformCanvas || !waveformContainer) {
      console.error('必要なDOM要素が見つかりません:', {
        audioElement: !!audioElement,
        waveformCanvas: !!waveformCanvas,
        waveformContainer: !!waveformContainer
      });
      return false;
    }
    
    // イベントリスナーを設定
    setupEventListeners();
  }
  return true;
}

// 録音ファイルの再生
export async function playRecording(filepath) {
  console.log('playRecording called with filepath:', filepath);
  
  // DOM要素を初期化
  if (!initializeElements()) {
    console.error('再生に必要な要素が見つかりません。ページを再読み込みしてください。');
    return;
  }
  
  // 同じファイルが再生中または一時停止中の場合
  if (playerState.currentFilepath === filepath) {
    if (playerState.isPlaying) {
      // 再生中 → 一時停止
      pausePlayback();
      return;
    } else if (playerState.isPaused) {
      // 一時停止中 → 再開
      resumePlayback();
      return;
    }
  }

  // 別のファイルを再生中の場合は停止
  if (playerState.isPlaying || playerState.isPaused) {
    stopPlayback();
  }

  try {
    console.log('Starting playback...');
    // ファイルパスをTauri Asset URLに変換
    const assetUrl = convertFileSrc(filepath);
    console.log('Asset URL:', assetUrl);

    // 波形データを生成（バックグラウンドで）
    generateWaveform(filepath).then(waveformData => {
      playerState.waveformData = waveformData;
      console.log('波形データ設定完了:', waveformData.length, 'points');
    });

    // オーディオ要素の設定
    console.log('Setting audio source...');
    audioElement.src = assetUrl;
    audioElement.load();

    // 再生開始
    console.log('Starting audio playback...');
    await audioElement.play();
    console.log('Playback started successfully');

    // 状態更新
    playerState.isPlaying = true;
    playerState.currentFilepath = filepath;

    // 波形を再生モードに切り替え
    switchToPlaybackMode();

    // 履歴アイテムをハイライト
    highlightPlayingItem(filepath);

  } catch (error) {
    console.error('再生エラー:', error);
    console.error('ファイルの再生に失敗しました: ' + error);
  }
}

// 一時停止
function pausePlayback() {
  if (!playerState.isPlaying) return;

  audioElement.pause();
  playerState.isPlaying = false;
  playerState.isPaused = true;

  console.log('再生を一時停止しました');

  // ボタンアイコンとハイライトを更新
  highlightPlayingItem(playerState.currentFilepath);
}

// 再開
function resumePlayback() {
  if (!playerState.isPaused) return;

  audioElement.play();
  playerState.isPlaying = true;
  playerState.isPaused = false;

  console.log('再生を再開しました');

  // ボタンアイコンとハイライトを更新
  highlightPlayingItem(playerState.currentFilepath);
}

// 完全停止
export function stopPlayback() {
  if (!playerState.isPlaying && !playerState.isPaused) return;

  audioElement.pause();
  audioElement.currentTime = 0;

  playerState.isPlaying = false;
  playerState.isPaused = false;
  playerState.currentFilepath = null;
  playerState.waveformData = [];

  console.log('再生を停止しました');

  // 録音モードに戻る
  switchToRecordingMode();

  // ハイライト解除とボタンアイコンをリセット
  document.querySelectorAll('.history-item.playing').forEach(item => {
    item.classList.remove('playing');
  });
  
  document.querySelectorAll('.btn-play').forEach(btn => {
    btn.textContent = '▶️';
  });
}



// 波形生成（Tauri経由でファイルを読み込み）
async function generateWaveform(filepath) {
  try {
    console.log('波形生成開始:', filepath);
    
    // Tauri経由でファイルを読み込み
    const fileData = await invoke('read_audio_file', { filepath });
    console.log('ファイル読み込み完了:', fileData.length, 'bytes');

    // AudioContextでデコード
    const audioContext = new AudioContext();
    const arrayBuffer = new Uint8Array(fileData).buffer;
    const audioBuffer = await audioContext.decodeAudioData(arrayBuffer);
    
    console.log('オーディオデコード完了:', audioBuffer.duration, '秒');

    // チャンネルデータ取得（モノラルまたは左チャンネル）
    const channelData = audioBuffer.getChannelData(0);

    // ダウンサンプリング（200ポイントに圧縮）
    const samples = 200;
    const blockSize = Math.floor(channelData.length / samples);
    const levels = [];

    for (let i = 0; i < samples; i++) {
      const start = i * blockSize;
      const end = start + blockSize;
      let sum = 0;

      for (let j = start; j < end && j < channelData.length; j++) {
        sum += Math.abs(channelData[j]);
      }

      levels.push(sum / blockSize);
    }

    // 正規化: 最大値を1.0にスケーリング
    const maxLevel = Math.max(...levels);
    if (maxLevel > 0) {
      for (let i = 0; i < levels.length; i++) {
        levels[i] = levels[i] / maxLevel;
      }
      console.log('波形を正規化しました。最大値:', maxLevel);
    }

    console.log('波形データ生成完了:', levels.length, 'ポイント');
    return levels;
  } catch (error) {
    console.error('波形生成エラー:', error);
    return [];
  }
}

// 再生モードに切り替え
function switchToPlaybackMode() {
  waveformContainer.classList.add('playing');
  
  // 初期状態を描画
  drawPlaybackProgress(0);
}

// 録音モードに切り替え
function switchToRecordingMode() {
  waveformContainer.classList.remove('playing');
  
  // タイマー表示をリセット
  const timeDisplay = document.getElementById('recordingTime');
  if (timeDisplay) {
    timeDisplay.textContent = '00:00:00';
  }
  
  // 元の波形描画をトリガー（main.jsから）
  const event = new CustomEvent('resetWaveform');
  window.dispatchEvent(event);
}

// 再生プログレスバーを描画
function drawPlaybackProgress(progress) {
  if (!waveformCanvas || !audioElement) return;

  const ctx = waveformCanvas.getContext('2d');
  const { width, height } = waveformCanvas;

  // キャンバスをクリア
  ctx.clearRect(0, 0, width, height);

  // 背景
  ctx.fillStyle = '#f8f9fa';
  ctx.fillRect(0, 0, width, height);

  // 波形データがある場合は波形を表示
  if (playerState.waveformData && playerState.waveformData.length > 0) {
    const levels = playerState.waveformData;
    const barWidth = width / levels.length;
    const midY = height / 2;

    // 波形バー
    levels.forEach((level, i) => {
      const x = i * barWidth;
      const barHeight = level * height * 0.8;

      // 再生済み部分はグラデーション、未再生部分はグレー
      if (i / levels.length < progress) {
        const gradient = ctx.createLinearGradient(0, 0, 0, height);
        gradient.addColorStop(0, '#667eea');
        gradient.addColorStop(1, '#764ba2');
        ctx.fillStyle = gradient;
      } else {
        ctx.fillStyle = '#e9ecef';
      }

      ctx.fillRect(x, midY - barHeight / 2, barWidth - 1, barHeight);
    });

    // 再生位置マーカー（赤い縦線）
    const markerX = width * progress;
    ctx.strokeStyle = '#ff6b6b';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.moveTo(markerX, 0);
    ctx.lineTo(markerX, height);
    ctx.stroke();
  } else {
    // 波形データがない場合はプログレスバーを表示
    const barHeight = 40;
    const barY = (height - barHeight) / 2;
    const borderRadius = 20;

    // 背景バー（グレー）
    ctx.fillStyle = '#e9ecef';
    ctx.beginPath();
    ctx.roundRect(0, barY, width, barHeight, borderRadius);
    ctx.fill();

    // 再生済みバー（グラデーション）
    const progressWidth = width * progress;
    if (progressWidth > 0) {
      const gradient = ctx.createLinearGradient(0, barY, progressWidth, barY);
      gradient.addColorStop(0, '#667eea');
      gradient.addColorStop(1, '#764ba2');
      
      ctx.fillStyle = gradient;
      ctx.beginPath();
      ctx.roundRect(0, barY, progressWidth, barHeight, borderRadius);
      ctx.fill();
    }
  }

  // 時間表示（下部に表示）
  if (audioElement.duration > 0) {
    const currentTime = formatTime(audioElement.currentTime);
    const totalTime = formatTime(audioElement.duration);
    const timeText = `${currentTime} / ${totalTime}`;

    ctx.fillStyle = '#495057';
    ctx.font = 'bold 12px -apple-system, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'bottom';
    ctx.fillText(timeText, width / 2, height - 5);
  }
}

// イベントリスナーの設定
function setupEventListeners() {
  // 再生位置の更新（再生中または一時停止中）
  audioElement.addEventListener('timeupdate', () => {
    if ((playerState.isPlaying || playerState.isPaused) && audioElement.duration > 0) {
      const progress = audioElement.currentTime / audioElement.duration;
      drawPlaybackProgress(progress);

      // タイマー表示も更新（現在時間 / 全体時間）
      const timeDisplay = document.getElementById('recordingTime');
      if (timeDisplay) {
        const currentTime = formatTime(audioElement.currentTime);
        const totalTime = formatTime(audioElement.duration);
        timeDisplay.textContent = `${currentTime} / ${totalTime}`;
      }
    }
  });

  // 再生終了
  audioElement.addEventListener('ended', () => {
    stopPlayback();
  });

  // 波形クリックでシーク（再生中または一時停止中）
  waveformContainer.addEventListener('click', (e) => {
    if (!playerState.isPlaying && !playerState.isPaused) return;

    const rect = waveformCanvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const ratio = x / rect.width;

    if (audioElement.duration > 0) {
      audioElement.currentTime = ratio * audioElement.duration;
      console.log('シーク:', formatTime(audioElement.currentTime));
      
      // 一時停止中の場合は波形を手動更新
      if (playerState.isPaused) {
        const progress = audioElement.currentTime / audioElement.duration;
        drawPlaybackProgress(progress);
      }
    }
  });
}

// 履歴アイテムをハイライト
function highlightPlayingItem(filepath) {
  document.querySelectorAll('.history-item').forEach(item => {
    item.classList.remove('playing');
  });

  const isPlaying = playerState.isPlaying;
  
  document.querySelectorAll('.btn-play').forEach(btn => {
    if (btn.getAttribute('data-filepath') === filepath) {
      btn.closest('.history-item').classList.add('playing');
      // 再生中: ⏸️、一時停止中: ▶️
      btn.textContent = isPlaying ? '⏸️' : '▶️';
    } else {
      btn.textContent = '▶️';
    }
  });
}

// 時間フォーマット
function formatTime(seconds) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);

  return `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

// リセットイベント（main.jsから）
window.addEventListener('resetWaveform', () => {
  if (!playerState.isPlaying) {
    const ctx = waveformCanvas.getContext('2d');
    ctx.clearRect(0, 0, waveformCanvas.width, waveformCanvas.height);
  }
});
