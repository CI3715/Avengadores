Proyecto Cuentas Claras

Cuentas Claras es una aplicación para organizar el dinero personal. Permite crear cuentas y consultar cuánto dinero se registró en cada una, manteniendo separados los montos de distintas monedas. 

El proyecto también permite para registrar ingresos y gastos, corregir movimientos y crear categorías. Algunas de estas funciones todavía necesitan una pantalla para que el usuario pueda utilizarlas desde la ventana principal. 
La carpeta del proyecto se llama Avengadores, que corresponde al nombre del equipo. El nombre de la aplicación es Cuentas Claras. 

Hasta el momento, desde la aplicación se pueden hacer las siguientes funciones:

        1.	Crear una cuenta.
        2.	Ver cuentas y totales por moneda. 
        3.	Elegir una moneda.
        4.	Revisar si el servidor responde.
        5.	Registrar ingresos y gastos.
        6.	Corregir un movimiento.
        7.	Crear y consultar categorías.
        8.	Ver los movimientos y el saldo calculado de una cuenta.
La ventana principal permite cambiar entre Mis cuentas y Estado del servidor.

Asimismo, las herramientas utilizadas son las siguientes:

        1.	Rust: Contiene las reglas del dinero y las operaciones internas. También se usa para el servidor. 
        2.	Cargo: Descarga las dependencias de Rust y permite compilar y ejecutar pruebas. 
        3.	Tauri 2: Une las pantallas con el código Rust y permite abrir la aplicación como una ventana de escritorio. 
        4.	React: Construye los formularios, botones y pantallas. 
        5.	TypeScript: Ayuda a definir qué datos recibe y devuelve cada parte de la interfaz. 
        6.	Vite: Prepara y ejecuta la interfaz durante el desarrollo. 
        7.	SQLite: Guarda los datos en un archivo del equipo. 
        8.	rust_decimal: Permite calcular cantidades de dinero con precisión decimal. 
        9.	Axum y Tokio: Permiten ejecutar el servidor y responder a las consultas. 
        10.	Axios: Envía la consulta que comprueba si el servidor está activo. 
        11.	Serde y serde_json: Convierten los datos de Rust a un formato que se puede guardar o intercambiar. 
        12.	UUID y Chrono: Generan identificadores y manejan fechas y horas. 
        13.	Los archivos Cargo.toml y package.json indican qué necesita instalar el proyecto. 
        14.	Los archivos Cargo.lock y package-lock.json registran las versiones elegidas de esas dependencias.
            

Organización de las Carpetas
Las siguientes rutas parten de la carpeta principal Avengadores:

        1.	Cargo.toml: Reúne los paquetes de Rust del proyecto. 
        2.	crates/dominio/: Las reglas de cuentas, montos, monedas, movimientos y categorías. 
        3.	crates/aplicacion/: Los pasos necesarios para realizar cada operación. 
        4.	crates/aplicacion/src/dtos.rs: Las estructuras con los datos que reciben y devuelven las operaciones. 
        5.	crates/aplicacion/src/puertos/: Define qué deben hacer el almacenamiento, el reloj y el generador de identificadores. 
        6.	crates/infraestructura/: El código que guarda los datos y obtiene la hora y los identificadores reales. 
        7.	crates/*/tests/: Las pruebas de las distintas partes del programa. 
        8.	server_cc/: El servidor que responde a la consulta de estado.
        9.	tauri-app/src/: Las pantallas y los componentes de la interfaz
        10.	tauri-app/src/pantallas/: Las pantallas de cuentas y estado del servidor. 
        11.	tauri-app/src/componentes/: Botones, formularios, ventanas y mensajes compartidos.
        12.	tauri-app/src/servicios/ Las llamadas de la interfaz al código interno y al servidor. 
        13.	tauri-app/src/hooks/: El manejo de los datos, la espera y los errores de las consultas.
        14.	tauri-app/src-tauri/src/lib.rs: Abre la base de datos y conecta las operaciones de Rust con la interfaz.
        15.	tauri-app/src-tauri/tauri.conf.json: Configura la ventana y la construcción de la aplicación
