// ConnectionKey.tsx
import React, { useState } from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"
import { useNavigate } from "react-router-dom"
import useLocalStorageState from "../../hooks/useLocalStorage"
import { useTranslation } from "react-i18next"

const ConnectionKey: React.FC = () => {
  const [storedKey, setStoredKey] = useLocalStorageState<string>("connectionKey", "")
  const [tempKey, setTempKey] = useState<string>(storedKey)
  const [error, setError] = useState<string>("")
  const navigate = useNavigate()

  const handleDone = () => {
    if (!tempKey.trim()) {
      setError("Вы пытаетесь отправить пустую строку")
      return
    }
    setStoredKey(tempKey) // Сохраняем в localStorage только здесь
    navigate("/")
    console.log(tempKey)
  }

  const handleChange = (item: string) => {
    setTempKey(item)
    if (error && item.trim()) {
      setError("")
    }
  }

  const { t } = useTranslation()

  return (
    <main>
      <Navigation
        title={t("connectionKey")}
        onDone={handleDone}
      />
      <InputKey
        value={tempKey}
        onChange={handleChange}
        error={error}
      />
    </main>
  )
}

export default ConnectionKey
