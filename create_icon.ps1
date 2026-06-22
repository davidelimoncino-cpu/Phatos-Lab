# Script per creare un'icona semplice PNG
$width = 512
$height = 512

# Header PNG (8 bytes)
$pngHeader = [byte[]](0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)

# IHDR chunk
$ihdrData = [System.BitConverter]::GetBytes([System.Net.IPAddress]::HostToNetworkOrder($width))
$ihdrData += [System.BitConverter]::GetBytes([System.Net.IPAddress]::HostToNetworkOrder($height))
$ihdrData += [byte](8)  # bit depth
$ihdrData += [byte](6)  # color type (RGBA)
$ihdrData += [byte](0)  # compression
$ihdrData += [byte](0)  # filter
$ihdrData += [byte](0)  # interlace
$ihdrLength = [System.BitConverter]::GetBytes([System.Net.IPAddress]::HostToNetworkOrder($ihdrData.Length))
$ihdrCrc = [byte[]](0x00, 0x00, 0x00, 0x00) # placeholder CRC
$ihdrChunk = $ihdrLength + [byte[]](0x49, 0x48, 0x44, 0x52) + $ihdrData + $ihdrCrc

# IDAT chunk (semplice colore solido)
$colorData = @()
for ($i = 0; $i -lt ($width * $height * 4); $i += 4) {
    $colorData += [byte](66)   # R
    $colorData += [byte](135)  # G
    $colorData += [byte](245)  # B
    $colorData += [byte](255)  # A
}
# Comprimere usando zlib... troppo complesso per questo script

# Uso un approccio più semplice: creo un file HTML con Canvas per generare l'immagine
$html = @"
<!DOCTYPE html>
<html>
<head>
    <title>Crea Icona</title>
</head>
<body>
    <canvas id="canvas" width="512" height="512"></canvas>
    <script>
        const canvas = document.getElementById('canvas');
        const ctx = canvas.getContext('2d');
        
        // Sfondo blu
        ctx.fillStyle = '#4287F5';
        ctx.fillRect(0, 0, 512, 512);
        
        // Testo "P"
        ctx.fillStyle = 'white';
        ctx.font = 'bold 256px Arial';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText('P', 256, 256);
        
        // Scarica come PNG
        canvas.toBlob(function(blob) {
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'phatos_icon.png';
            a.click();
        });
    </script>
</body>
</html>
"@

$html | Out-File -FilePath "C:\phatos-lab\create_icon.html" -Encoding utf8
Write-Host "File HTML creato. Apri C:\phatos-lab\create_icon.html nel browser per generare l'icona."
