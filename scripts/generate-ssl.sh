#!/bin/bash
# scripts/generate-ssl.sh

echo "🔐 Generating SSL certificates..."

# Create SSL directory
mkdir -p ssl

# Generate private key
openssl genrsa -out ssl/key.pem 2048

# Generate certificate signing request
openssl req -new -key ssl/key.pem -out ssl/csr.pem -subj "/C=US/ST=State/L=City/O=Organization/CN=localhost"

# Generate self-signed certificate
openssl x509 -req -days 365 -in ssl/csr.pem -signkey ssl/key.pem -out ssl/cert.pem

echo "✅ SSL certificates generated in ./ssl/"
echo "📋 Files created:"
echo "   - ssl/key.pem (private key)"
echo "   - ssl/csr.pem (certificate signing request)"
echo "   - ssl/cert.pem (self-signed certificate)"
echo ""
echo "⚠️  For production, use certificates from a trusted CA like Let's Encrypt"