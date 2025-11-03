import React, { ChangeEvent, useState } from "react"
import CustomInput from "../../../UI/CustomInput/CustomInput"

const InputKey: React.FC = () => {
  const [key, setKey] = useState("")

  console.log(key)

  return (
    <form>
      <CustomInput
        type="text"
        placeholder="Key"
        disabled={false}
        value={key}
        onChange={(e: ChangeEvent<HTMLInputElement>) => setKey(e.target.value)}
      />
    </form>
  )
}

export default InputKey
