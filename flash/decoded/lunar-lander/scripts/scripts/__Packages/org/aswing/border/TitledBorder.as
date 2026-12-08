class org.aswing.border.TitledBorder extends org.aswing.border.DecorateBorder
{
   var align;
   var beveled;
   var color;
   var edge;
   var font;
   var lineColor;
   var lineLightColor;
   var lineThickness;
   var position;
   var round;
   var textFieldExtent;
   var textFields;
   var title;
   static var DEFAULT_LINE_THICKNESS = 1;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   static var GAP = 1;
   function TitledBorder(interior, title, position, align, edge, round)
   {
      super(interior);
      this.title = title;
      this.position = position != undefined ? position : TOP;
      this.align = align != undefined ? align : CENTER;
      this.edge = edge != undefined ? edge : 0;
      this.round = round != undefined ? round : 0;
      this.font = DEFAULT_FONT;
      this.color = DEFAULT_COLOR;
      this.lineColor = DEFAULT_LINE_COLOR;
      this.lineLightColor = DEFAULT_LINE_LIGHT_COLOR;
      this.lineThickness = DEFAULT_LINE_THICKNESS;
      this.beveled = true;
      this.textFields = new org.aswing.util.HashMap();
      this.textFieldExtent = this.font.getASTextFormat().getTextExtent(title);
   }
   static function get DEFAULT_FONT()
   {
      return org.aswing.UIManager.getFont("systemFont");
   }
   static function get DEFAULT_COLOR()
   {
      return org.aswing.ASColor.BLACK;
   }
   static function get DEFAULT_LINE_COLOR()
   {
      return org.aswing.ASColor.GRAY;
   }
   static function get DEFAULT_LINE_LIGHT_COLOR()
   {
      return org.aswing.ASColor.WHITE;
   }
   function paintBorderImp(c, g, bounds)
   {
      var _loc9_ = TextField(this.textFields["get"](c.getID()));
      if(_loc9_ == null)
      {
         _loc9_ = c.createTextField("titleBorder");
         if(_loc9_ != null)
         {
            this.textFields.put(c.getID(),_loc9_);
         }
      }
      if(_loc9_ == null)
      {
         return undefined;
      }
      var _loc19_ = Math.ceil(this.textFieldExtent.getTextFieldHeight());
      var _loc5_ = bounds.x + this.lineThickness * 0.5;
      var _loc3_ = bounds.y + this.lineThickness * 0.5;
      if(this.position == TOP)
      {
         _loc3_ += _loc19_ / 2;
      }
      var _loc13_ = bounds.width - this.lineThickness;
      var _loc12_ = bounds.height - this.lineThickness - _loc19_ / 2;
      if(this.beveled)
      {
         _loc13_ -= this.lineThickness;
         _loc12_ -= this.lineThickness;
      }
      var _loc6_ = _loc5_ + _loc13_;
      var _loc4_ = _loc3_ + _loc12_;
      var _loc8_ = new org.aswing.geom.Rectangle();
      var _loc14_ = new org.aswing.geom.Rectangle(bounds);
      var _loc16_ = this.title;
      var _loc17_ = this.position;
      var _loc18_ = this.align;
      var _loc10_ = new org.aswing.graphics.Pen(this.lineColor,this.lineThickness);
      var _loc7_;
      var _loc11_;
      if(this.round <= 0)
      {
         if(bounds.width <= this.edge * 2)
         {
            g.drawRectangle(_loc10_,_loc5_,_loc3_,_loc13_,_loc12_);
            if(this.beveled)
            {
               _loc10_.setASColor(this.lineLightColor);
               g.beginDraw(_loc10_);
               g.moveTo(_loc5_ + this.lineThickness,_loc4_ - this.lineThickness);
               g.lineTo(_loc5_ + this.lineThickness,_loc3_ + this.lineThickness);
               g.lineTo(_loc6_ - this.lineThickness,_loc3_ + this.lineThickness);
               g.moveTo(_loc6_ + this.lineThickness,_loc3_);
               g.lineTo(_loc6_ + this.lineThickness,_loc4_ + this.lineThickness);
               g.lineTo(_loc5_,_loc4_ + this.lineThickness);
            }
            _loc9_.text = "";
         }
         else
         {
            _loc14_.x += this.edge;
            _loc14_.width -= this.edge * 2;
            _loc16_ = org.aswing.ASWingUtils.layoutText(this.font,_loc16_,_loc17_,_loc18_,_loc14_,_loc8_);
            g.beginDraw(_loc10_);
            if(this.position == TOP)
            {
               g.moveTo(_loc8_.x - GAP,_loc3_);
               g.lineTo(_loc5_,_loc3_);
               g.lineTo(_loc5_,_loc4_);
               g.lineTo(_loc6_,_loc4_);
               g.lineTo(_loc6_,_loc3_);
               g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc3_);
            }
            else
            {
               g.moveTo(_loc8_.x - GAP,_loc4_);
               g.lineTo(_loc5_,_loc4_);
               g.lineTo(_loc5_,_loc3_);
               g.lineTo(_loc6_,_loc3_);
               g.lineTo(_loc6_,_loc4_);
               g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc4_);
            }
            g.endDraw();
            if(this.beveled)
            {
               _loc10_.setASColor(this.lineLightColor);
               g.beginDraw(_loc10_);
               if(this.position == TOP)
               {
                  g.moveTo(_loc8_.x - GAP,_loc3_ + this.lineThickness);
                  g.lineTo(_loc5_ + this.lineThickness,_loc3_ + this.lineThickness);
                  g.lineTo(_loc5_ + this.lineThickness,_loc4_ - this.lineThickness);
                  g.moveTo(_loc5_,_loc4_ + this.lineThickness);
                  g.lineTo(_loc6_ + this.lineThickness,_loc4_ + this.lineThickness);
                  g.lineTo(_loc6_ + this.lineThickness,_loc3_);
                  g.moveTo(_loc6_ - this.lineThickness,_loc3_ + this.lineThickness);
                  g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc3_ + this.lineThickness);
               }
               else
               {
                  g.moveTo(_loc8_.x - GAP,_loc4_ + this.lineThickness);
                  g.lineTo(_loc5_,_loc4_ + this.lineThickness);
                  g.moveTo(_loc5_ + this.lineThickness,_loc4_ - this.lineThickness);
                  g.lineTo(_loc5_ + this.lineThickness,_loc3_ + this.lineThickness);
                  g.lineTo(_loc6_ - this.lineThickness,_loc3_ + this.lineThickness);
                  g.moveTo(_loc6_ + this.lineThickness,_loc3_);
                  g.lineTo(_loc6_ + this.lineThickness,_loc4_ + this.lineThickness);
                  g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc4_ + this.lineThickness);
               }
               g.endDraw();
            }
         }
      }
      else if(bounds.width <= this.edge * 2 + this.round * 2)
      {
         if(this.beveled)
         {
            g.drawRoundRect(new org.aswing.graphics.Pen(this.lineLightColor,this.lineThickness),_loc5_ + this.lineThickness,_loc3_ + this.lineThickness,_loc13_,_loc12_,Math.min(this.round,Math.min(_loc13_ / 2,_loc12_ / 2)));
         }
         g.drawRoundRect(_loc10_,_loc5_,_loc3_,_loc13_,_loc12_,Math.min(this.round,Math.min(_loc13_ / 2,_loc12_ / 2)));
         _loc9_.text = "";
      }
      else
      {
         _loc14_.x += this.edge + this.round;
         _loc14_.width -= (this.edge + this.round) * 2;
         _loc16_ = org.aswing.ASWingUtils.layoutText(this.font,_loc16_,_loc17_,_loc18_,_loc14_,_loc8_);
         _loc7_ = this.round;
         if(this.beveled)
         {
            _loc10_.setASColor(this.lineLightColor);
            g.beginDraw(_loc10_);
            _loc11_ = this.lineThickness;
            _loc5_ += _loc11_;
            _loc6_ += _loc11_;
            _loc3_ += _loc11_;
            _loc4_ += _loc11_;
            if(this.position == TOP)
            {
               g.moveTo(_loc8_.x - GAP,_loc3_);
               g.lineTo(_loc5_ + _loc7_,_loc3_);
               g.curveTo(_loc5_,_loc3_,_loc5_,_loc3_ + _loc7_);
               g.lineTo(_loc5_,_loc4_ - _loc7_);
               g.curveTo(_loc5_,_loc4_,_loc5_ + _loc7_,_loc4_);
               g.lineTo(_loc6_ - _loc7_,_loc4_);
               g.curveTo(_loc6_,_loc4_,_loc6_,_loc4_ - _loc7_);
               g.lineTo(_loc6_,_loc3_ + _loc7_);
               g.curveTo(_loc6_,_loc3_,_loc6_ - _loc7_,_loc3_);
               g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc3_);
            }
            else
            {
               g.moveTo(_loc8_.x + _loc8_.width + GAP,_loc4_);
               g.lineTo(_loc6_ - _loc7_,_loc4_);
               g.curveTo(_loc6_,_loc4_,_loc6_,_loc4_ - _loc7_);
               g.lineTo(_loc6_,_loc3_ + _loc7_);
               g.curveTo(_loc6_,_loc3_,_loc6_ - _loc7_,_loc3_);
               g.lineTo(_loc5_ + _loc7_,_loc3_);
               g.curveTo(_loc5_,_loc3_,_loc5_,_loc3_ + _loc7_);
               g.lineTo(_loc5_,_loc4_ - _loc7_);
               g.curveTo(_loc5_,_loc4_,_loc5_ + _loc7_,_loc4_);
               g.lineTo(_loc8_.x - GAP,_loc4_);
            }
            g.endDraw();
            _loc5_ -= _loc11_;
            _loc6_ -= _loc11_;
            _loc3_ -= _loc11_;
            _loc4_ -= _loc11_;
         }
         _loc10_.setASColor(this.lineColor);
         g.beginDraw(_loc10_);
         if(this.position == TOP)
         {
            g.moveTo(_loc8_.x - GAP,_loc3_);
            g.lineTo(_loc5_ + _loc7_,_loc3_);
            g.curveTo(_loc5_,_loc3_,_loc5_,_loc3_ + _loc7_);
            g.lineTo(_loc5_,_loc4_ - _loc7_);
            g.curveTo(_loc5_,_loc4_,_loc5_ + _loc7_,_loc4_);
            g.lineTo(_loc6_ - _loc7_,_loc4_);
            g.curveTo(_loc6_,_loc4_,_loc6_,_loc4_ - _loc7_);
            g.lineTo(_loc6_,_loc3_ + _loc7_);
            g.curveTo(_loc6_,_loc3_,_loc6_ - _loc7_,_loc3_);
            g.lineTo(_loc8_.x + _loc8_.width + GAP,_loc3_);
         }
         else
         {
            g.moveTo(_loc8_.x + _loc8_.width + GAP,_loc4_);
            g.lineTo(_loc6_ - _loc7_,_loc4_);
            g.curveTo(_loc6_,_loc4_,_loc6_,_loc4_ - _loc7_);
            g.lineTo(_loc6_,_loc3_ + _loc7_);
            g.curveTo(_loc6_,_loc3_,_loc6_ - _loc7_,_loc3_);
            g.lineTo(_loc5_ + _loc7_,_loc3_);
            g.curveTo(_loc5_,_loc3_,_loc5_,_loc3_ + _loc7_);
            g.lineTo(_loc5_,_loc4_ - _loc7_);
            g.curveTo(_loc5_,_loc4_,_loc5_ + _loc7_,_loc4_);
            g.lineTo(_loc8_.x - GAP,_loc4_);
         }
         g.endDraw();
      }
      _loc9_.text = _loc16_;
      org.aswing.ASWingUtils.applyTextFontAndColor(_loc9_,this.font,this.color);
      _loc9_._x = _loc8_.x;
      _loc9_._y = _loc8_.y;
   }
   function getBorderInsetsImp(c, bounds)
   {
      var _loc2_ = Math.ceil(this.lineThickness * 2 + this.round - this.round * 0.707106781186547);
      var _loc3_ = new org.aswing.Insets(_loc2_,_loc2_,_loc2_,_loc2_);
      if(this.position == BOTTOM)
      {
         _loc3_.bottom += Math.ceil(this.textFieldExtent.getTextFieldHeight());
      }
      else
      {
         _loc3_.top += Math.ceil(this.textFieldExtent.getTextFieldHeight());
      }
      return _loc3_;
   }
   function uninstallBorderImp(com)
   {
      var _loc2_ = TextField(this.textFields.remove(com.getID()));
      _loc2_.removeTextField();
   }
   function getFont()
   {
      return this.font;
   }
   function setFont(font)
   {
      if(this.font != font)
      {
         if(font == null)
         {
            font = DEFAULT_FONT;
         }
         this.font = font;
         this.textFieldExtent = font.getASTextFormat().getTextExtent(this.title);
      }
   }
   function getLineColor()
   {
      return this.lineColor;
   }
   function setLineColor(lineColor)
   {
      this.lineColor = lineColor;
   }
   function getLineLightColor()
   {
      return this.lineLightColor;
   }
   function setLineLightColor(lineLightColor)
   {
      this.lineLightColor = lineLightColor;
   }
   function isBeveled()
   {
      return this.beveled;
   }
   function setBeveled(b)
   {
      this.beveled = b;
   }
   function getEdge()
   {
      return this.edge;
   }
   function setEdge(edge)
   {
      this.edge = edge;
   }
   function getTitle()
   {
      return this.title;
   }
   function setTitle(title)
   {
      if(this.title != title)
      {
         this.title = title;
         this.textFieldExtent = this.font.getASTextFormat().getTextExtent(title);
      }
   }
   function getRound()
   {
      return this.round;
   }
   function setRound(round)
   {
      this.round = round;
   }
   function getColor()
   {
      return this.color;
   }
   function setColor(color)
   {
      this.color = color;
   }
   function getAlign()
   {
      return this.align;
   }
   function setAlign(align)
   {
      this.align = align;
   }
   function getPosition()
   {
      return this.position;
   }
   function setPosition(position)
   {
      this.position = position;
   }
   function getLineThickness()
   {
      return this.lineThickness;
   }
   function setLineThickness(lineThickness)
   {
      this.lineThickness = lineThickness;
   }
}
