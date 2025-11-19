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

// Инициализация режима из LocalStorage сразу в стейте
const getInitialRegime = (): Regime => {
  try {
    const saved = localStorage.getItem("current-regime")
    return (saved as Regime) || "global"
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
      // Синхронизация с LS
      localStorage.setItem("current-regime", action.payload)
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
