package javax.xml.transform.stream

open class StreamResult : javax.xml.transform.Result {
    private var outputStream: java.io.OutputStream? = null
    private var writer: java.io.Writer? = null
    private var systemId: String? = null
    constructor() : super()
    constructor(outputStream: java.io.OutputStream?) : super() { this.outputStream = outputStream }
    constructor(writer: java.io.Writer?) : super() { this.writer = writer }
    constructor(systemId: String?) : super() { this.systemId = systemId }
    open fun getOutputStream(): java.io.OutputStream? = outputStream
    open fun setOutputStream(outputStream: java.io.OutputStream?) { this.outputStream = outputStream }
    open fun getWriter(): java.io.Writer? = writer
    open fun setWriter(writer: java.io.Writer?) { this.writer = writer }
    open fun getSystemId(): String? = systemId
    open fun setSystemId(systemId: String?) { this.systemId = systemId }
}

open class StreamSource : javax.xml.transform.Source {
    private var inputStream: java.io.InputStream? = null
    private var reader: java.io.Reader? = null
    private var systemId: String? = null
    constructor() : super()
    constructor(inputStream: java.io.InputStream?) : super() { this.inputStream = inputStream }
    constructor(reader: java.io.Reader?) : super() { this.reader = reader }
    constructor(systemId: String?) : super() { this.systemId = systemId }
    open fun getInputStream(): java.io.InputStream? = inputStream
    open fun setInputStream(inputStream: java.io.InputStream?) { this.inputStream = inputStream }
    open fun getReader(): java.io.Reader? = reader
    open fun setReader(reader: java.io.Reader?) { this.reader = reader }
    open fun getSystemId(): String? = systemId
    open fun setSystemId(systemId: String?) { this.systemId = systemId }
}
