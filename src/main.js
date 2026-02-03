import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// 状態管理
const state = {
  isRecording: false,
  isPaused: false,
  startTime: 0,
  pausedTime: 0,
  countdownInterval: null,
  stopTimerStart: 0,
  audioLevels: [], // 音声レベルの履歴
  maxLevels: 200,  // 保持する最大データポイント数
};

// DOM要素
const elements = {
  recordBtn: document.getElementById('recordBtn'),
  pauseBtn: document.getElementById('pauseBtn'),
  recordingTime: document.getElementById('recordingTime'),
  countdownInfo: document.getElementById('countdownInfo'),
  waveform: document.getElementById('waveform'),
  statusText: document.getElementById('statusText'),
  outputDir: document.getElementById('outputDir'),
  selectDirBtn: document.getElementById('selectDirBtn'),
  openDirBtn: document.getElementById('openDirBtn'),
  filenamePattern: document.getElementById('filenamePattern'),
  silenceThreshold: document.getElementById('silenceThreshold'),
  silenceDuration: document.getElementById('silenceDuration'),
  silenceDetection: document.getElementById('silenceDetection'),
  removeSilenceImmediately: document.getElementById('removeSilenceImmediately'),
  outputFormat: document.getElementById('outputFormat'),
  startTimer: document.getElementById('startTimer'),
  stopTimer: document.getElementById('stopTimer'),
};

// 波形描画
function drawWaveform() {
  const canvas = elements.waveform;
  const ctx = canvas.getContext('2d');

  canvas.width = canvas.offsetWidth;
  canvas.height = canvas.offsetHeight;

  // 背景をクリア
  ctx.fillStyle = '#f8f9fa';
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  if (state.audioLevels.length === 0) {
    // プレースホルダーの波形
    ctx.strokeStyle = '#dee2e6';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, canvas.height / 2);
    ctx.lineTo(canvas.width, canvas.height / 2);
    ctx.stroke();
    return;
  }

  // 中央線
  ctx.strokeStyle = '#dee2e6';
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(0, canvas.height / 2);
  ctx.lineTo(canvas.width, canvas.height / 2);
  ctx.stroke();

  // 波形を描画（グラデーション）
  const pointWidth = canvas.width / state.maxLevels;
  const centerY = canvas.height / 2;
  const maxAmplitude = canvas.height / 2 - 10;

  // グラデーション作成
  const gradient = ctx.createLinearGradient(0, 0, canvas.width, 0);
  gradient.addColorStop(0, '#667eea');
  gradient.addColorStop(1, '#764ba2');

  ctx.strokeStyle = gradient;
  ctx.lineWidth = 2;
  ctx.beginPath();

  for (let i = 0; i < state.audioLevels.length; i++) {
    const x = (state.maxLevels - state.audioLevels.length + i) * pointWidth;
    const amplitude = state.audioLevels[i] * maxAmplitude;
    const y = centerY - amplitude;

    if (i === 0) {
      ctx.moveTo(x, y);
    } else {
      ctx.lineTo(x, y);
    }
  }

  ctx.stroke();

  // 反転した波形も描画（下側）
  ctx.beginPath();
  for (let i = 0; i < state.audioLevels.length; i++) {
    const x = (state.maxLevels - state.audioLevels.length + i) * pointWidth;
    const amplitude = state.audioLevels[i] * maxAmplitude;
    const y = centerY + amplitude;

    if (i === 0) {
      ctx.moveTo(x, y);
    } else {
      ctx.lineTo(x, y);
    }
  }

  ctx.stroke();
}

// 音声レベルイベントのリスナー
async function setupAudioLevelListener() {
  await listen('audio-level', (event) => {
    const { level, recorded_duration } = event.payload;

    // レベルを追加（最大値を制限）
    state.audioLevels.push(Math.min(level * 2, 1.0)); // 感度を2倍に

    // 古いデータを削除
    if (state.audioLevels.length > state.maxLevels) {
      state.audioLevels.shift();
    }

    // 波形を再描画
    drawWaveform();

    // 録音時間を更新（実際に録音された時間）
    if (state.isRecording && !state.isPaused) {
      elements.recordingTime.textContent = formatTime(recorded_duration);
    }
  });
}

// 時間フォーマット関数
function formatTime(seconds) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);

  return [hours, minutes, secs]
    .map(v => v.toString().padStart(2, '0'))
    .join(':');
}

// カウントダウン更新
function updateCountdown() {
  if (state.stopTimerStart > 0) {
    const stopDelayValue = parseInt(elements.stopTimer.value) || 0;
    const elapsed = (Date.now() - state.stopTimerStart) / 1000;
    const remaining = Math.max(0, stopDelayValue - elapsed);

    if (remaining > 0) {
      elements.countdownInfo.textContent = `${Math.ceil(remaining)}秒後に自動停止`;
    } else {
      elements.countdownInfo.textContent = '';
    }
  }
}

// 録音開始/停止の切り替え
async function toggleRecording() {
  if (!state.isRecording) {
    // 録音開始
    await startRecording();
  } else {
    // 録音停止
    await stopRecording();
  }
}

// 録音開始
async function startRecording() {
  try {
    const startDelayValue = parseInt(elements.startTimer.value) || 0;
    const stopDelayValue = parseInt(elements.stopTimer.value);

    // 開始タイマーのカウントダウン表示
    if (startDelayValue > 0) {
      let remaining = startDelayValue;
      elements.countdownInfo.textContent = `${remaining}秒後に録音開始`;
      elements.statusText.textContent = '開始待機中';

      const startCountdownInterval = setInterval(() => {
        remaining--;
        if (remaining > 0) {
          elements.countdownInfo.textContent = `${remaining}秒後に録音開始`;
        } else {
          clearInterval(startCountdownInterval);
          elements.countdownInfo.textContent = '';
        }
      }, 1000);
    }

    const config = {
      outputDir: elements.outputDir.value || null,
      filenamePattern: elements.filenamePattern.value,
      silenceThreshold: parseFloat(elements.silenceThreshold.value),
      silenceDuration: parseFloat(elements.silenceDuration.value),
      silenceDetection: elements.silenceDetection.checked,
      removeSilenceImmediately: elements.removeSilenceImmediately.checked,
      outputFormat: elements.outputFormat.value,
      startDelay: startDelayValue,
      stopDelay: !isNaN(stopDelayValue) && stopDelayValue > 0 ? stopDelayValue : null,
    };

    await invoke('start_recording', { config });

    state.isRecording = true;
    state.isPaused = false;
    state.startTime = Date.now();
    state.pausedTime = 0;
    state.audioLevels = [];

    // 停止タイマーのカウントダウン開始
    if (!isNaN(stopDelayValue) && stopDelayValue > 0) {
      state.stopTimerStart = Date.now();
      state.countdownInterval = setInterval(updateCountdown, 100);
    }

    // ボタンの状態更新
    elements.recordBtn.classList.add('recording');
    elements.recordBtn.innerHTML = `
      <svg class="icon" viewBox="0 0 24 24">
        <rect x="6" y="6" width="12" height="12"/>
      </svg>
    `;
    elements.pauseBtn.disabled = false;
    elements.statusText.textContent = '録音中';

    // タイマーはバックエンドから送信される recorded_duration を使用するため、
    // setInterval は不要
  } catch (error) {
    console.error('録音開始エラー:', error);
    elements.statusText.textContent = `エラー: ${error}`;
  }
}

// 一時停止
async function pauseRecording() {
  try {
    if (state.isPaused) {
      await invoke('resume_recording');
      state.pauseStartTime = 0;
      elements.pauseBtn.classList.remove('paused');
      elements.pauseBtn.innerHTML = `
        <svg class="icon" viewBox="0 0 24 24">
          <rect x="6" y="4" width="4" height="16"/>
          <rect x="14" y="4" width="4" height="16"/>
        </svg>
      `;
      elements.statusText.textContent = '録音中';
      state.isPaused = false;
    } else {
      await invoke('pause_recording');
      state.pauseStartTime = Date.now();
      elements.pauseBtn.classList.add('paused');
      elements.pauseBtn.innerHTML = `
        <svg class="icon" viewBox="0 0 24 24">
          <polygon points="5 3 19 12 5 21 5 3"/>
        </svg>
      `;
      elements.statusText.textContent = '一時停止中';
      state.isPaused = true;
    }
  } catch (error) {
    console.error('一時停止エラー:', error);
    elements.statusText.textContent = `エラー: ${error}`;
  }
}

// 録音停止
async function stopRecording() {
  try {
    await invoke('stop_recording');

    state.isRecording = false;
    state.isPaused = false;
    state.stopTimerStart = 0;

    clearInterval(state.countdownInterval);

    // ボタンの状態をリセット
    elements.recordBtn.classList.remove('recording');
    elements.recordBtn.innerHTML = `
      <svg class="icon" viewBox="0 0 24 24">
        <circle cx="12" cy="12" r="8"/>
      </svg>
    `;
    elements.pauseBtn.disabled = true;
    elements.pauseBtn.classList.remove('paused');
    elements.pauseBtn.innerHTML = `
      <svg class="icon" viewBox="0 0 24 24">
        <rect x="6" y="4" width="4" height="16"/>
        <rect x="14" y="4" width="4" height="16"/>
      </svg>
    `;
    elements.recordingTime.textContent = '00:00:00';
    elements.countdownInfo.textContent = '';
    elements.statusText.textContent = '待機中';

    // 波形をリセット
    state.audioLevels = [];
    drawWaveform();
  } catch (error) {
    console.error('録音停止エラー:', error);
    elements.statusText.textContent = `エラー: ${error}`;
  }
}

// ディレクトリ選択
async function selectOutputDirectory() {
  try {
    const dir = await invoke('select_output_directory');
    if (dir) {
      elements.outputDir.value = dir;
      await saveConfig();
    }
  } catch (error) {
    console.error('ディレクトリ選択エラー:', error);
  }
}

// 設定を保存
let saveConfigTimeout = null;
async function saveConfig() {
  // デバウンス処理（1秒後に保存）
  if (saveConfigTimeout) {
    clearTimeout(saveConfigTimeout);
  }

  saveConfigTimeout = setTimeout(async () => {
    try {
      const config = {
        outputDir: elements.outputDir.value || null,
        filenamePattern: elements.filenamePattern.value,
        silenceThreshold: parseFloat(elements.silenceThreshold.value),
        silenceDuration: parseFloat(elements.silenceDuration.value),
        silenceDetection: elements.silenceDetection.checked,
        removeSilenceImmediately: elements.removeSilenceImmediately.checked,
        outputFormat: elements.outputFormat.value,
      };

      await invoke('save_config', { config });
      console.log('設定を保存しました');
    } catch (error) {
      console.error('設定保存エラー:', error);
    }
  }, 1000);
}

// 出力先ディレクトリを開く
async function openOutputDirectory() {
  try {
    const dir = elements.outputDir.value || elements.outputDir.placeholder;
    if (dir) {
      await invoke('open_output_directory', { path: dir });
    }
  } catch (error) {
    console.error('ディレクトリを開くエラー:', error);
  }
}

// 初期化
async function init() {
  // イベントリスナー設定
  elements.recordBtn.addEventListener('click', toggleRecording);
  elements.pauseBtn.addEventListener('click', pauseRecording);
  elements.selectDirBtn.addEventListener('click', selectOutputDirectory);
  elements.openDirBtn.addEventListener('click', openOutputDirectory);

  // 波形の初期化
  drawWaveform();
  window.addEventListener('resize', drawWaveform);

  // 音声レベルイベントのリスナーを設定
  await setupAudioLevelListener();

  // デフォルト設定を読み込み
  try {
    const config = await invoke('get_config');
    if (config.outputDir) {
      elements.outputDir.value = config.outputDir;
    } else {
      // デフォルトパスを表示
      elements.outputDir.placeholder = '~/Downloads';
    }
    elements.filenamePattern.value = config.filenamePattern;
    elements.silenceThreshold.value = config.silenceThreshold;
    elements.silenceDuration.value = config.silenceDuration;
    elements.silenceDetection.checked = config.silenceDetection;
    elements.removeSilenceImmediately.checked = config.removeSilenceImmediately || false;
    elements.outputFormat.value = config.outputFormat || 'wav';
  } catch (error) {
    console.error('設定読み込みエラー:', error);
  }

  // 設定フィールドの変更イベントリスナー
  elements.outputDir.addEventListener('change', saveConfig);
  elements.filenamePattern.addEventListener('change', saveConfig);
  elements.silenceThreshold.addEventListener('change', saveConfig);
  elements.silenceDuration.addEventListener('change', saveConfig);
  elements.silenceDetection.addEventListener('change', saveConfig);
  elements.removeSilenceImmediately.addEventListener('change', saveConfig);
  elements.outputFormat.addEventListener('change', saveConfig);

  elements.statusText.textContent = '待機中';

  // タブ切り替え機能
  setupTabs();
}

// タブ切り替え
function setupTabs() {
  const tabButtons = document.querySelectorAll('.tab-button');
  const tabPanels = document.querySelectorAll('.tab-panel');

  tabButtons.forEach(button => {
    button.addEventListener('click', () => {
      const tabName = button.getAttribute('data-tab');

      // ボタンのアクティブ状態を更新
      tabButtons.forEach(btn => {
        btn.classList.toggle('active', btn.getAttribute('data-tab') === tabName);
      });

      // パネルの表示を切り替え
      tabPanels.forEach(panel => {
        panel.classList.toggle('active', panel.id === `${tabName}-tab`);
      });

      // 履歴タブに切り替えた時は履歴を読み込む
      if (tabName === 'history') {
        import('./history.js').then(module => {
          module.loadHistory();
        });
      }
    });
  });
}

// アプリ起動時に初期化
init();
