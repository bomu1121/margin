const DEVICE_KEY = 'wensu.mobile.device-id'

function deviceId(): string {
  const stored = localStorage.getItem(DEVICE_KEY)
  if (stored) return stored
  const created = crypto.randomUUID()
  localStorage.setItem(DEVICE_KEY, created)
  return created
}

let lastMillis = 0
let counter = 0

export function nextHlc(): string {
  const now = Date.now()
  if (now > lastMillis) {
    lastMillis = now
    counter = 0
  } else {
    counter += 1
  }
  return `${String(lastMillis).padStart(13, '0')}-${String(counter).padStart(5, '0')}-${deviceId()}`
}
