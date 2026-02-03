#ifndef AUDIO_CAPTURE_H
#define AUDIO_CAPTURE_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

// オーディオコールバック関数の型定義
// samples: オーディオサンプルデータ
// sample_count: 総サンプル数（全チャンネル分）
// channel_count: チャンネル数
// sample_rate: サンプルレート（Hz）
// user_data: ユーザーデータ
typedef void (*AudioDataCallback)(const float* samples, uint32_t sample_count, uint32_t channel_count, uint32_t sample_rate, void* user_data);

// オーディオキャプチャハンドル
typedef void* AudioCaptureHandle;

// オーディオキャプチャを開始
AudioCaptureHandle audio_capture_start(AudioDataCallback callback, void* user_data);

// オーディオキャプチャを停止
void audio_capture_stop(AudioCaptureHandle handle);

// エラーメッセージを取得
const char* audio_capture_get_error(void);

#ifdef __cplusplus
}
#endif

#endif // AUDIO_CAPTURE_H
