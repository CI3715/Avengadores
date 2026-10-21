// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";

function App() {

  return(
    <div className="contenedores">
      <SideBar titulo="barra" />

      <MainPage />
    </div>
  );
}

export default App
