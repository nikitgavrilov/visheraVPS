// ProtectedRoute.tsx (новый компонент)
import React from "react"
import { Navigate } from "react-router-dom"
import { useAuth } from "../hooks/tauri/useAuth"

interface ProtectedRouteProps {
  children: React.ReactNode
}

const ProtectedRoute: React.FC<ProtectedRouteProps> = ({ children }) => {
  const { isAuthenticated, loading } = useAuth()

  if (loading) {
    return <div>Loading...</div> // Или ваш компонент загрузки
  }

  if (!isAuthenticated) {
    return (
      <Navigate
        to="/"
        replace
      />
    )
  }

  return <>{children}</>
}

export default ProtectedRoute
