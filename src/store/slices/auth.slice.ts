// C:\Projects\current\Vishera\src\store\slices\auth.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"
import { UserSession } from "../../config/tauri.commands.config"

interface AuthState {
  user: UserSession | null
  isAuthenticated: boolean
  loading: boolean
  error: string | null
  initialized: boolean // Флаг, что первая проверка прошла
}

const initialState: AuthState = {
  user: null,
  isAuthenticated: false,
  loading: true, // При первом старте приложения мы загружаемся
  error: null,
  initialized: false,
}

const authSlice = createSlice({
  name: "auth",
  initialState,
  reducers: {
    authStart(state) {
      // Не сбрасываем user в null, чтобы не мигало при ревалидации
      state.loading = true
      state.error = null
    },
    authSuccess(state, action: PayloadAction<UserSession>) {
      state.user = action.payload
      state.isAuthenticated = true
      state.loading = false
      state.error = null
      state.initialized = true
    },
    authFailure(state, action: PayloadAction<string>) {
      state.user = null
      state.isAuthenticated = false
      state.loading = false
      state.error = action.payload
      state.initialized = true
    },
    logoutSuccess(state) {
      state.user = null
      state.isAuthenticated = false
      state.loading = false
      state.error = null
    },
  },
})

export const { authStart, authSuccess, authFailure, logoutSuccess } = authSlice.actions
export default authSlice.reducer
