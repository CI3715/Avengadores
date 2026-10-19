import { Fetchinador } from "./red";

import "./App.css";
import logo1 from './assets/dolar-de-saco.svg';

// temporal, deberia crearse una carpeta de componentes 
// interface RespuestaPing {
//   estado: string;
//   mensaje: string;
//   version: string;
//   timestamp: string;
// }

interface sidebarArg{
  titulo: string
}

function SideBarButton(){
  return(
    <div className="SideBar-Button">
      <div className="sidebar-iconito">
        <img src={logo1} alt="saco de monedas" />
      </div>
      <div className="sidebar-text">
        inicio
      </div>
    </div>
  );
}
function SideBar({titulo}: sidebarArg){
  return(
      <div className="sidebar">
          <p>{titulo}</p>
          <SideBarButton />
          <SideBarButton />
      </div>
  );
} 

function MainPage(){
  return(
    <div className="page">
      <p>page</p>
    </div>
  );
}

function Status(){
    const {data, loading, error, statusCode, latencia, verificar} = Fetchinador('http://127.0.0.1:3000/ping')
  return(
    <div>
      <h1> Cuentas Claras </h1>

      <button onClick={verificar} disabled={loading}>
        Verificar Conexión con el Servidor
      </button>

      <p>
        Estado:{" "}
        {loading ? "Verificando..." : data ? "Conectado" : error ? "Error" : "Desconectado"}
      </p>

      {data && (
        <ul>
          <li>Mensaje: {data.mensaje}</li>
          <li>Versión: {data.version}</li>
          <li>Latencia: {latencia} ms</li>
          <li>Código HTTP: {statusCode}</li>
        </ul>
      )}
      {error && <p>{error}</p>}
    </div>
  );
}
function App() {



  return(
    <div className="contenedores">
      <SideBar titulo="barra" />
      
      <MainPage />  
    </div>
  );
}


// export function Fetchinador(url: string) {
//   const [data, setData] = useState<RespuestaPing | null>(null);
//   const [loading, setLoading] = useState(false);
//   const [error, setError] = useState<string | null>(null);
//   const [statusCode, setStatusCode] = useState(-1);
//   const [latencia, setLatencia] = useState<number | null>(null);

//   const verificar = () => {
//     setLoading(true)
//     setError(null)
//     setData(null)
//     setLatencia(null)

//     // medir el tiempo de inicio para calcular la latencia
//     const inicio = performance.now()

//     axios
//       .get(url)
//       .then((response) => {
//         setData(response.data);
//         setStatusCode(response.status)
//       })
//       .catch((error) => {
//         if(error.response){ // EL SERVIDOR RESPONDIO, pero con error... ñoelamadre
//           setStatusCode(error.response.status)
//           setError(`El servidor respondió con un error (código ${error.response.status})`);
//         }
//         else{ // y este adicional para cuando el server esta apagafo y no recive respuesta
//           setStatusCode(0)
//           setError(`No se recibió respuesta del servidor`);
//         }
//       } )
//       .finally(() => {
//         setLatencia(Math.round(performance.now() - inicio)) // calcular la latencia en milisegundos
//         setLoading(false)
//       })
//   } 
//   return {data, loading, error, statusCode, latencia, verificar}
// }

export default App