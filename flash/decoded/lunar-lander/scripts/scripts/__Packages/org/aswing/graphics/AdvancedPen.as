class org.aswing.graphics.AdvancedPen extends org.aswing.graphics.Pen
{
   var _alpha;
   var _color;
   var _thickness;
   var capsStyle;
   var jointStyle;
   var miterLimit;
   var noScale;
   var pixelHinting;
   function AdvancedPen(color, thickness, pixelHinting, noScale, capsStyle, jointStyle, miterLimit)
   {
      super(color,thickness);
      this.pixelHinting = pixelHinting;
      this.noScale = noScale;
      this.capsStyle = capsStyle;
      this.jointStyle = jointStyle;
      this.miterLimit = miterLimit;
   }
   function setTo(target)
   {
      target.lineStyle(this._thickness,this._color,this._alpha,this.pixelHinting,this.noScale,this.capsStyle,this.jointStyle,this.miterLimit);
   }
   function getNoScale()
   {
      return this.noScale;
   }
   function setNoScale(noScale)
   {
      this.noScale = noScale;
   }
   function getPixelHinting()
   {
      return this.pixelHinting;
   }
   function setPixelHinting(pixelHinting)
   {
      this.pixelHinting = pixelHinting;
   }
   function getCapsStyle()
   {
      return this.capsStyle;
   }
   function setCapsStyle(capsStyle)
   {
      this.capsStyle = capsStyle;
   }
   function getMiterLimit()
   {
      return this.miterLimit;
   }
   function setMiterLimit(miterLimit)
   {
      this.miterLimit = miterLimit;
   }
   function getJointStyle()
   {
      return this.jointStyle;
   }
   function setJointStyle(jointStyle)
   {
      this.jointStyle = jointStyle;
   }
}
