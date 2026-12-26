import RiceMathQuad

// The integral of x squared from 0 to 1 with the QAGS rule.
let result = try Quad.qags({ (x: Double) in x * x }, 0.0, 1.0)
print("value = \(result.value)")
print("status = \(result.status)")

// An input that the library rejects gives an error with its kind and field.
do {
    _ = try Quad.qag({ (x: Double) in x }, 0.0, 1.0, pair: 0)
} catch let error as QuadError {
    print("error kind = \(error.kind), field = \(error.field)")
}
