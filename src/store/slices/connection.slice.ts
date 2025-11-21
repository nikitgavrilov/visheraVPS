// C:\Projects\current\Vishera\src\store\slices\connection.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"
import { Regime } from "../../types/IRegime"
import { VisheraStatus } from "../../config/tauri.commands.config"

interface ConnectionState {
  currentRegime: Regime
  status: VisheraStatus | null
  isConnecting: boolean
  isReconnecting: boolean
  error: string | null
  validationError: string | null
}

const getInitialRegime = (): Regime => {
  try {
    const saved = localStorage.getItem("current-regime")
    if (!saved) return "global"
    // Пробуем распарсить JSON, если сохраняли через JSON.stringify
    try {
      const parsed = JSON.parse(saved)
      if (parsed === "global" || parsed === "custom ru") {
        return parsed
      }
      return saved as Regime
    } catch {
      // Если это просто строка
      if (saved === "global" || saved === "custom ru") {
        return saved as Regime
      }
    }
    return "global"
  } catch {
    return "global"
  }
}

const initialState: ConnectionState = {
  currentRegime: getInitialRegime(),
  status: null,
  isConnecting: false,
  isReconnecting: false,
  error: null,
  validationError: null,
}

const connectionSlice = createSlice({
  name: "connection",
  initialState,
  reducers: {
    setRegime(state, action: PayloadAction<Regime>) {
      state.currentRegime = action.payload
      localStorage.setItem("current-regime", JSON.stringify(action.payload))
    },
    setConnectionStatus(state, action: PayloadAction<VisheraStatus | null>) {
      state.status = action.payload
    },
    setIsConnecting(state, action: PayloadAction<boolean>) {
      state.isConnecting = action.payload
    },
    setIsReconnecting(state, action: PayloadAction<boolean>) {
      state.isReconnecting = action.payload
    },
    setConnectionError(state, action: PayloadAction<string | null>) {
      state.error = action.payload
    },
    setValidationError(state, action: PayloadAction<string | null>) {
      state.validationError = action.payload
    },
    clearErrors(state) {
      state.error = null
      state.validationError = null
    },
  },
})

// ВОТ ЗДЕСЬ ЭКСПОРТИРУЮТСЯ НУЖНЫЕ МЕТОДЫ
export const {
  setRegime,
  setConnectionStatus,
  setIsConnecting,
  setIsReconnecting,
  setConnectionError,
  setValidationError,
  clearErrors,
} = connectionSlice.actions

export default connectionSlice.reducer
