<script setup>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/tauri";

const text = ref("");
const speed = ref(100);
const errorRate = ref(5);
const humanLike = ref(true);
const isTyping = ref(false);
const notification = ref("");
const debugInfo = ref("");

// Debug: Check Tauri environment on mount
onMounted(() => {
  const debug = [];
  debug.push(`window.__TAURI__: ${typeof window.__TAURI__}`);
  debug.push(`window.__TAURI_IPC__: ${typeof window.__TAURI_IPC__}`);
  debug.push(`Location: ${window.location.href}`);

  if (window.__TAURI__) {
    debug.push(`__TAURI__ keys: ${Object.keys(window.__TAURI__).join(", ")}`);
  }

  debugInfo.value = debug.join("\n");
  console.log("Tauri Debug Info:", debug);
});

const startTyping = async () => {
  if (!text.value.trim()) {
    notification.value = "Please enter some text to type";
    setTimeout(() => {
      notification.value = "";
    }, 3000);
    return;
  }

  isTyping.value = true;
  notification.value = "Typing will start in 3 seconds. Switch to your target window!";

  try {
    const result = await invoke("start_typing", {
      text: text.value,
      speed: parseInt(speed.value, 10),
      errorRate: parseFloat(errorRate.value),
      humanLike: humanLike.value,
    });

    notification.value =
      result === "canceled" ? "Typing stopped." : "Typing completed!";
  } catch (error) {
    notification.value = `Error: ${error}`;
    console.error("Invoke error:", error);
    debugInfo.value = `Error details:\n${JSON.stringify(error, null, 2)}\n\n${debugInfo.value}`;
  } finally {
    isTyping.value = false;
    setTimeout(() => {
      notification.value = "";
    }, 3000);
  }
};

const stopTyping = async () => {
  if (!isTyping.value) {
    return;
  }

  notification.value = "Stopping typing...";

  try {
    await invoke("stop_typing");
  } catch (error) {
    notification.value = `Error: ${error}`;
    console.error("Stop invoke error:", error);
  }
};
</script>

<template>
  <div class="container">
    <h1>TypinTool</h1>

    <div class="main-layout">
      <!-- Left: Text area -->
      <div class="text-area-container">
        <label for="text">Text to type:</label>
        <textarea
          id="text"
          v-model="text"
          placeholder="Enter the text you want to type..."
        ></textarea>
      </div>

      <!-- Right: Controls -->
      <div class="controls-panel">
        <div class="control-group">
          <label for="speed">
            Speed: <span class="range-value">{{ speed }}ms</span>
          </label>
          <input
            id="speed"
            type="range"
            min="20"
            max="300"
            v-model="speed"
            :disabled="isTyping"
          />
          <div class="range-labels">
            <span>Fast</span>
            <span>Slow</span>
          </div>
        </div>

        <div class="control-group">
          <label for="error-rate">
            Error Rate: <span class="range-value">{{ errorRate }}%</span>
          </label>
          <input
            id="error-rate"
            type="range"
            min="0"
            max="20"
            step="0.5"
            v-model="errorRate"
            :disabled="isTyping"
          />
          <div class="range-labels">
            <span>0%</span>
            <span>20%</span>
          </div>
        </div>

        <div class="control-group checkbox-group">
          <label class="checkbox-label">
            <input type="checkbox" v-model="humanLike" :disabled="isTyping" />
            <span>Human-like rhythm</span>
          </label>
          <small class="hint">Varies typing speed naturally</small>
        </div>

        <div class="button-group">
          <button @click="startTyping" :disabled="isTyping">
            {{ isTyping ? "Typing..." : "Start Typing" }}
          </button>
          <button
            v-if="isTyping"
            class="secondary-button"
            @click="stopTyping"
          >
            Stop Typing
          </button>
        </div>

        <div class="notification" :class="{ show: notification }">
          {{ notification }}
        </div>

        <!-- Debug Panel (collapsed by default) -->
        <details class="debug-panel">
          <summary>Debug Info</summary>
          <pre>{{ debugInfo }}</pre>
        </details>
      </div>
    </div>
  </div>
</template>

<style>
* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: #333;
  background-color: white;
  margin: 0;
  padding: 0;
}

.container {
  width: 100%;
  height: 100%;
  padding: 0.75rem 0.75rem 1rem;
  background-color: white;
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}

h1 {
  text-align: center;
  margin-bottom: 1.25rem;
  color: #4f46e5;
  font-size: 1.5rem;
}

.main-layout {
  display: flex;
  gap: 1rem;
  flex: 1;
  min-height: 0;
}

.text-area-container {
  flex: 1;
  min-width: 200px;
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding-bottom: 0.5rem;
}

.text-area-container label {
  display: block;
  margin-bottom: 0.5rem;
  font-weight: 500;
}

textarea {
  width: 100%;
  flex: 1;
  min-height: 0;
  padding: 0.75rem;
  border: 1px solid #d1d5db;
  border-radius: 4px;
  font-family: inherit;
  font-size: 1rem;
  resize: none;
  line-height: 1.5;
}

textarea:focus {
  outline: none;
  border-color: #4f46e5;
  box-shadow: 0 0 0 3px rgba(79, 70, 229, 0.1);
}

.controls-panel {
  width: 160px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  min-height: 0;
  overflow-y: auto;
  padding-right: 0.25rem;
}

.control-group {
  margin-bottom: 0;
}

label {
  display: block;
  margin-bottom: 0.25rem;
  font-weight: 500;
  font-size: 0.9rem;
}

input[type="range"] {
  width: 100%;
  margin-top: 0.25rem;
}

.range-value {
  font-weight: bold;
  color: #4f46e5;
}

.range-labels {
  display: flex;
  justify-content: space-between;
  font-size: 0.75rem;
  color: #6b7280;
  margin-top: 0.125rem;
}

.checkbox-group {
  padding: 0.75rem;
  background-color: #f8fafc;
  border-radius: 4px;
  border: 1px solid #e2e8f0;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: pointer;
  margin-bottom: 0;
}

.checkbox-label input[type="checkbox"] {
  width: 18px;
  height: 18px;
  accent-color: #4f46e5;
}

.hint {
  display: block;
  font-size: 0.75rem;
  color: #6b7280;
  margin-top: 0.25rem;
}

.button-group {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  margin-top: auto;
}

button {
  width: 100%;
  padding: 0.75rem;
  background-color: #4f46e5;
  color: white;
  border: none;
  border-radius: 4px;
  font-size: 1rem;
  font-weight: 500;
  cursor: pointer;
  transition: background-color 0.2s;
}

button:hover:not(:disabled) {
  background-color: #4338ca;
}

.secondary-button {
  background-color: #e2e8f0;
  color: #1e293b;
}

.secondary-button:hover:not(:disabled) {
  background-color: #cbd5e1;
}

button:disabled {
  background-color: #9ca3af;
  cursor: not-allowed;
}

.notification {
  padding: 0.5rem;
  background-color: #fef3c7;
  border: 1px solid #fcd34d;
  border-radius: 4px;
  text-align: center;
  font-size: 0.85rem;
  opacity: 0;
  transition: opacity 0.3s;
}

.notification.show {
  opacity: 1;
}

.debug-panel {
  margin-top: 1.5rem;
  padding: 0.75rem;
  background-color: #1e293b;
  border-radius: 4px;
  color: #94a3b8;
  font-size: 0.75rem;
  overflow: hidden;
}

.debug-panel summary {
  color: #f8fafc;
  cursor: pointer;
  font-weight: 500;
}

.debug-panel pre {
  font-family: "Fira Code", "Consolas", monospace;
  font-size: 0.7rem;
  white-space: pre-wrap;
  word-break: break-all;
  margin-top: 0.5rem;
  max-height: 12rem;
  overflow-y: auto;
  padding-right: 0.25rem;
}
</style>
