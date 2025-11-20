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

// Функция для безопасного чтения и парсинга из LocalStorage
const getInitialRegime = (): Regime => {
  try {
    const saved = localStorage.getItem("current-regime")
    if (!saved) return "global"

    // Пытаемся распарсить, так как старый хук сохранял данные через JSON.stringify
    // Это превращало "global" в "\"global\""
    try {
      const parsed = JSON.parse(saved)
      // Если распарсилось в валидную строку режима - возвращаем
      if (parsed === "global" || parsed === "custom ru") {
        return parsed
      }
      // Если это просто строка без кавычек (новый формат), JSON.parse может упасть или вернуть то же самое
      return saved as Regime
    } catch {
      // Если JSON.parse упал (например, там просто текст global без кавычек), возвращаем как есть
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
      // Сохраняем в формате JSON, чтобы поддерживать совместимость с возможными старыми хуками
      // и чтобы при перезагрузке getInitialRegime корректно это читал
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
