import React from "react"
import Navigation from "../../components/UI/Navigation/Navigation"
import InputKey from "../../components/parts/connection-key/InputKey/InputKey"

const ConnectionKey: React.FC = () => {
  return (
    <main>
      <Navigation title="Connection Key" />
      <InputKey />
    </main>
  )
}

export default ConnectionKey
