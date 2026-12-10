import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";

export function useAppVersion() {
  const [version, setVersion] = useState<string>("");

  useEffect(() => {
    let active = true;

    getVersion()
      .then((v) => {
        if (active) setVersion(v);
      })
      .catch((err) => {
        console.error("No se pudo obtener la versión de Tauri:", err);
      });

    return () => {
      active = false;
    };
  }, []);

  return version;
}