class org.aswing.border.BevelBorder extends org.aswing.border.DecorateBorder
{
   var bevelType;
   var highlightInner;
   var highlightOuter;
   var shadowInner;
   var shadowOuter;
   var thickness;
   static var RAISED = 0;
   static var LOWERED = 1;
   function BevelBorder(interior, bevelType, highlightOuterColor, highlightInnerColor, shadowOuterColor, shadowInnerColor, thickness)
   {
      super(interior);
      this.bevelType = bevelType;
      if(highlightInnerColor != undefined && shadowOuterColor == undefined)
      {
         this.highlightOuter = highlightOuterColor.brighter();
         this.highlightInner = highlightOuterColor;
         this.shadowOuter = shadowOuterColor;
         this.shadowInner = shadowOuterColor.brighter();
      }
      else
      {
         this.highlightOuter = highlightOuterColor;
         this.highlightInner = highlightInnerColor;
         this.shadowOuter = shadowOuterColor;
         this.shadowInner = shadowInnerColor;
      }
      if(thickness == undefined)
      {
         thickness = 2;
      }
      this.thickness = thickness;
   }
   function paintBorderImp(c, g, b)
   {
      if(this.bevelType == RAISED)
      {
         this.paintRaisedBevel(c,g,b.x,b.y,b.width,b.height);
      }
      else
      {
         this.paintLoweredBevel(c,g,b.x,b.y,b.width,b.height);
      }
   }
   function getBorderInsetsImp(c, bounds)
   {
      return new org.aswing.Insets(this.thickness,this.thickness,this.thickness,this.thickness);
   }
   function setThickness(t)
   {
      this.thickness = t;
   }
   function getThickness()
   {
      return this.thickness;
   }
   function getHighlightOuterColorWith(c)
   {
      var _loc2_ = this.getHighlightOuterColor();
      if(_loc2_ == undefined)
      {
         _loc2_ = c.getBackground().brighter().brighter();
      }
      return _loc2_;
   }
   function getHighlightInnerColorWith(c)
   {
      var _loc2_ = this.getHighlightInnerColor();
      if(_loc2_ == undefined)
      {
         _loc2_ = c.getBackground().brighter();
      }
      return _loc2_;
   }
   function getShadowInnerColorWith(c)
   {
      var _loc2_ = this.getShadowInnerColor();
      if(_loc2_ == undefined)
      {
         _loc2_ = c.getBackground().darker();
      }
      return _loc2_;
   }
   function getShadowOuterColorWith(c)
   {
      var _loc2_ = this.getShadowOuterColor();
      if(_loc2_ == undefined)
      {
         _loc2_ = c.getBackground().darker().darker();
      }
      return _loc2_;
   }
   function setHighlightOuterColor(color)
   {
      this.highlightOuter = color;
   }
   function getHighlightOuterColor()
   {
      return this.highlightOuter;
   }
   function setHighlightInnerColor(color)
   {
      this.highlightInner = color;
   }
   function getHighlightInnerColor()
   {
      return this.highlightInner;
   }
   function setShadowInnerColor(color)
   {
      this.shadowInner = color;
   }
   function getShadowInnerColor()
   {
      return this.shadowInner;
   }
   function setShadowOuterColor(color)
   {
      this.shadowOuter = color;
   }
   function getShadowOuterColor()
   {
      return this.shadowOuter;
   }
   function setBevelType(bevelType)
   {
      this.bevelType = bevelType;
   }
   function getBevelType()
   {
      return this.bevelType;
   }
   function paintRaisedBevel(c, g, x, y, width, height)
   {
      var _loc6_ = height;
      var _loc7_ = width;
      var _loc2_ = this.thickness / 2;
      x += _loc2_ / 2;
      y += _loc2_ / 2;
      _loc7_ -= _loc2_;
      _loc6_ -= _loc2_;
      var _loc5_ = new org.aswing.graphics.AdvancedPen(this.getHighlightOuterColorWith(c),_loc2_,undefined,"normal","square","miter");
      g.drawLine(_loc5_,x,y,x,y + _loc6_ - 1 * _loc2_);
      g.drawLine(_loc5_,x + 1 * _loc2_,y,x + _loc7_ - 1 * _loc2_,y);
      _loc5_.setASColor(this.getHighlightInnerColorWith(c));
      g.drawLine(_loc5_,x + 1 * _loc2_,y + 1 * _loc2_,x + 1 * _loc2_,y + _loc6_ - 2 * _loc2_);
      g.drawLine(_loc5_,x + 2 * _loc2_,y + 1 * _loc2_,x + _loc7_ - 2 * _loc2_,y + 1 * _loc2_);
      _loc5_.setASColor(this.getShadowOuterColorWith(c));
      g.drawLine(_loc5_,x,y + _loc6_ - 0 * _loc2_,x + _loc7_ - 0 * _loc2_,y + _loc6_ - 0 * _loc2_);
      g.drawLine(_loc5_,x + _loc7_ - 0 * _loc2_,y,x + _loc7_ - 0 * _loc2_,y + _loc6_ - 1 * _loc2_);
      _loc5_.setASColor(this.getShadowInnerColorWith(c));
      g.drawLine(_loc5_,x + 1 * _loc2_,y + _loc6_ - 1 * _loc2_,x + _loc7_ - 1 * _loc2_,y + _loc6_ - 1 * _loc2_);
      g.drawLine(_loc5_,x + _loc7_ - 1 * _loc2_,y + 1 * _loc2_,x + _loc7_ - 1 * _loc2_,y + _loc6_ - 2 * _loc2_);
   }
   function paintLoweredBevel(c, g, x, y, width, height)
   {
      var _loc6_ = height;
      var _loc7_ = width;
      var _loc2_ = this.thickness / 2;
      x += _loc2_ / 2;
      y += _loc2_ / 2;
      _loc7_ -= _loc2_;
      _loc6_ -= _loc2_;
      var _loc5_ = new org.aswing.graphics.AdvancedPen(this.getShadowInnerColorWith(c),_loc2_,undefined,"normal","square","miter");
      g.drawLine(_loc5_,x,y,x,y + _loc6_ - 1 * _loc2_);
      g.drawLine(_loc5_,x + 1 * _loc2_,y,x + _loc7_ - 1 * _loc2_,y);
      _loc5_.setASColor(this.getShadowOuterColorWith(c));
      g.drawLine(_loc5_,x + 1 * _loc2_,y + 1 * _loc2_,x + 1 * _loc2_,y + _loc6_ - 2 * _loc2_);
      g.drawLine(_loc5_,x + 2 * _loc2_,y + 1 * _loc2_,x + _loc7_ - 2 * _loc2_,y + 1 * _loc2_);
      _loc5_.setASColor(this.getHighlightOuterColorWith(c));
      g.drawLine(_loc5_,x,y + _loc6_ - 0 * _loc2_,x + _loc7_ - 0 * _loc2_,y + _loc6_ - 0 * _loc2_);
      g.drawLine(_loc5_,x + _loc7_ - 0 * _loc2_,y,x + _loc7_ - 0 * _loc2_,y + _loc6_ - 1 * _loc2_);
      _loc5_.setASColor(this.getHighlightInnerColorWith(c));
      g.drawLine(_loc5_,x + 1 * _loc2_,y + _loc6_ - 1 * _loc2_,x + _loc7_ - 1 * _loc2_,y + _loc6_ - 1 * _loc2_);
      g.drawLine(_loc5_,x + _loc7_ - 1 * _loc2_,y + 1 * _loc2_,x + _loc7_ - 1 * _loc2_,y + _loc6_ - 2 * _loc2_);
   }
}
