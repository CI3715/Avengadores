// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
import { useState } from "react";
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";
import MisCuentasPantalla from "./pantallas/mis-cuentas/MisCuentasPantalla";
import EstadoServidorPantalla from "./pantallas/estado-servidor/EstadoServidorPantalla";

export type Pantalla = "mis-cuentas" | "estado-servidor";

function App() {
  const [pantalla, setPantalla] = useState<Pantalla>("mis-cuentas");

  return (
    <div className="contenedores">
      <SideBar pantallaActiva={pantalla} onNavegar={setPantalla} />

      <MainPage>
        {pantalla === "mis-cuentas" && <MisCuentasPantalla />}
        {pantalla === "estado-servidor" && <EstadoServidorPantalla />}
      </MainPage>
    </div>
  );
}

export default App
