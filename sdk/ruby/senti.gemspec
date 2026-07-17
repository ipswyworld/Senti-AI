# frozen_string_literal: true

require_relative "lib/senti/version"

Gem::Specification.new do |spec|
  spec.name          = "senti-sdk"
  spec.version       = Senti::VERSION
  spec.summary       = "Official Ruby client SDK for the Senti v2 API."
  spec.authors       = ["Senti"]
  spec.license       = "MIT"
  spec.files         = Dir["lib/**/*.rb"]
  spec.require_paths = ["lib"]
  spec.required_ruby_version = ">= 2.7"

  # Deliberately no external runtime dependencies: uses only Ruby stdlib
  # (net/http, json, openssl, uri) to avoid pulling in httparty/faraday/etc.
end
