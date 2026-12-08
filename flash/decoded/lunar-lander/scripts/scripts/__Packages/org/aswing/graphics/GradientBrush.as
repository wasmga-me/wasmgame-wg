class org.aswing.graphics.GradientBrush implements org.aswing.graphics.Brush
{
   var alphas;
   var colors;
   var fillType;
   var matrix;
   var ratios;
   static var LINEAR = "linear";
   static var RADIAL = "radial";
   function GradientBrush(fillType, colors, alphas, ratios, matrix)
   {
      this.fillType = fillType;
      this.colors = colors;
      this.alphas = alphas;
      this.ratios = ratios;
      this.matrix = matrix;
   }
   static function createMatrix(x, y, width, height, direction)
   {
      return {matrixType:"box",x:x,y:y,w:width,h:height,r:direction};
   }
   function getFillType()
   {
      return this.fillType;
   }
   function setFillType(t)
   {
      this.fillType = t;
   }
   function getColors()
   {
      return this.colors;
   }
   function setColors(cs)
   {
      this.colors = cs;
   }
   function getAlphas()
   {
      return this.alphas;
   }
   function setAlphas(as)
   {
      this.alphas = as;
   }
   function getRatios()
   {
      return this.ratios;
   }
   function setRatios(rs)
   {
      this.ratios = rs;
   }
   function getMatrix()
   {
      return this.matrix;
   }
   function setMatrix(m)
   {
      this.matrix = m;
   }
   function beginFill(target)
   {
      target.beginGradientFill(this.fillType,this.colors,this.alphas,this.ratios,this.matrix);
   }
   function endFill(target)
   {
      target.endFill();
   }
}
