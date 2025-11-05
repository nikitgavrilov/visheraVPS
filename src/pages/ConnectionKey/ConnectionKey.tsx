// ConnectionKey.tsx:
import React, { useState } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../../hooks/useLocalStorage"

const ConnectionKey: React.FC = () => {
  const [key, setKey] = useLocalStorageState<string>("connectionKey", "")
  const [error, setError] = useState<string>("")
  const navigate = useNavigate()

  const handleDone = () => {
    if (!key.trim()) {
      setError("Вы пытаетесь отправить пустую строку")
      return
    }
    navigate("/")
    console.log(key)
  }

  const handleChange = (item: string) => {
    setKey(item)
    if (error && item.trim()) {
      setError("")
    }
  }

  return (
    <main>
      <Navigation
        title="Connection Key"
        onDone={handleDone}
      />
      <InputKey
        value={key}
        onChange={handleChange}
        error={error}
      />
    </main>
  )
}

export default ConnectionKey
