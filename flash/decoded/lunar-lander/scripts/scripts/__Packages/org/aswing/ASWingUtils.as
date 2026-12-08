class org.aswing.ASWingUtils
{
   static var ROOT;
   static var displayableComponents;
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   static var HORIZONTAL = org.aswing.ASWingConstants.HORIZONTAL;
   static var VERTICAL = org.aswing.ASWingConstants.VERTICAL;
   static var initialStageWidth = Stage.width;
   static var initialStageHeight = Stage.height;
   function ASWingUtils()
   {
   }
   static function getScreenCenterPosition()
   {
      var _loc1_ = getVisibleMaximizedBounds();
      return new org.aswing.geom.Point(_loc1_.x + _loc1_.width / 2,_loc1_.y + _loc1_.height / 2);
   }
   static function getVisibleMaximizedBounds(mc)
   {
      var _loc4_ = Stage.width;
      var _loc5_ = Stage.height;
      var _loc6_ = Stage.align;
      var _loc3_ = _loc4_ - initialStageWidth;
      var _loc2_ = _loc5_ - initialStageHeight;
      var _loc1_ = new org.aswing.geom.Rectangle(0,0,_loc4_,_loc5_);
      if(mc != undefined)
      {
         mc.globalToLocal(_loc1_);
      }
      switch(_loc6_)
      {
         case "T":
            _loc1_.x -= _loc3_ / 2;
            break;
         case "B":
            _loc1_.x -= _loc3_ / 2;
            _loc1_.y -= _loc2_;
            break;
         case "L":
            _loc1_.y -= _loc2_ / 2;
            break;
         case "R":
            _loc1_.x -= _loc3_;
            _loc1_.y -= _loc2_ / 2;
            break;
         default:
            _loc1_.x -= _loc3_ / 2;
            _loc1_.y -= _loc2_ / 2;
            break;
         case "RT":
         case "TR":
            _loc1_.x -= _loc3_;
            break;
         case "LB":
         case "BL":
            _loc1_.y -= _loc2_;
            break;
         case "RB":
         case "BR":
            _loc1_.x -= _loc3_;
            _loc1_.y -= _loc2_;
            break;
         case "LT":
         case "TL":
      }
      _loc1_.x = Math.ceil(_loc1_.x);
      _loc1_.y = Math.ceil(_loc1_.y);
      _loc1_.width = Math.floor(_loc1_.width);
      _loc1_.height = Math.floor(_loc1_.height);
      return _loc1_;
   }
   static function addDisplayableComponent(com)
   {
      if(displayableComponents == undefined)
      {
         displayableComponents = new org.aswing.util.HashMap();
      }
      displayableComponents.put(com.getID(),com);
   }
   static function removeDisplayableComponent(com)
   {
      displayableComponents.remove(com.getID(),com);
   }
   static function getDisplayableComponent(id)
   {
      return displayableComponents["get"](id);
   }
   static function setRootMovieClip(root)
   {
      ROOT = root;
   }
   static function getRootMovieClip()
   {
      if(ROOT == undefined)
      {
         return _root;
      }
      return ROOT;
   }
   static function createPaneToHold(com, layout, constraints)
   {
      var _loc1_ = new org.aswing.JPanel(layout);
      _loc1_.setOpaque(false);
      _loc1_.append(com,constraints);
      return _loc1_;
   }
   static function getWindowAncestor(c)
   {
      while(c != null)
      {
         if(c instanceof org.aswing.JWindow)
         {
            return org.aswing.JWindow(c);
         }
         c = c.getParent();
      }
      return null;
   }
   static function getPopupAncestor(c)
   {
      while(c != null)
      {
         if(c instanceof org.aswing.overflow.JPopup)
         {
            return org.aswing.overflow.JPopup(c);
         }
         c = c.getParent();
      }
      return null;
   }
   static function getOwnerAncestor(c)
   {
      var _loc1_ = getPopupAncestor(c);
      if(_loc1_ == null)
      {
         return c.getComponentRootAncestorMovieClip();
      }
      return _loc1_;
   }
   static function getAncestorComponent(c)
   {
      while(c != null)
      {
         if(c instanceof org.aswing.MCPanel)
         {
            return org.aswing.Container(c);
         }
         c = c.getParent();
      }
      return null;
   }
   static function updateAllComponentUI()
   {
      var _loc2_ = org.aswing.MCPanel.getMCPanels();
      var _loc3_ = _loc2_.length;
      var _loc1_ = 0;
      while(_loc1_ < _loc3_)
      {
         updateComponentTreeUI(org.aswing.MCPanel(_loc2_[_loc1_]));
         _loc1_ = _loc1_ + 1;
      }
   }
   static function updateComponentTreeUI(com)
   {
      var _loc1_ = getRoot(com);
      updateChildrenUI(_loc1_);
   }
   static function updateChildrenUI(c)
   {
      c.updateUI();
      var _loc2_;
      var _loc1_;
      if(c instanceof org.aswing.Container)
      {
         _loc2_ = org.aswing.Container(c);
         _loc1_ = _loc2_.getComponentCount() - 1;
         while(_loc1_ >= 0)
         {
            updateChildrenUI(_loc2_.getComponent(_loc1_));
            _loc1_ = _loc1_ - 1;
         }
      }
   }
   static function getRoot(c)
   {
      var _loc2_ = 10000;
      while(c.getParent() != null && _loc2_ > 0)
      {
         c = c.getParent();
         _loc2_ = _loc2_ - 1;
      }
      return c;
   }
   static function boundsTextField(tf, r)
   {
      tf._x = r.x;
      tf._y = r.y;
      tf._width = r.width;
      tf._height = r.height;
   }
   static function applyTextFontAndColor(text, font, color)
   {
      var _loc1_ = font.getASTextFormat();
      applyTextFormatAndColor(text,_loc1_,color);
   }
   static function applyTextFont(text, font)
   {
      font.getASTextFormat().applyToTextCurrentAndNew(text);
   }
   static function applyTextFormat(text, textFormat)
   {
      textFormat.applyToTextCurrentAndNew(text);
   }
   static function applyTextColor(text, color)
   {
      if(text.textColor != color.getRGB())
      {
         text.textColor = color.getRGB();
      }
      if(text._alpha != color.getAlpha())
      {
         text._alpha = color.getAlpha();
      }
   }
   static function applyTextFormatAndColor(text, textFormat, color)
   {
      applyTextFormat(text,textFormat);
      applyTextColor(text,color);
   }
   static function layoutCompoundLabel(f, text, icon, verticalAlignment, horizontalAlignment, verticalTextPosition, horizontalTextPosition, viewR, iconR, textR, textIconGap)
   {
      if(icon != null)
      {
         iconR.width = icon.getIconWidth();
         iconR.height = icon.getIconHeight();
      }
      else
      {
         iconR.width = iconR.height = 0;
      }
      var _loc14_ = f.getASTextFormat();
      var _loc10_ = text == null || text == "";
      var _loc15_;
      if(_loc10_)
      {
         textR.width = textR.height = 0;
      }
      else
      {
         _loc15_ = _loc14_.getTextExtent(text);
         textR.width = Math.ceil(_loc15_.getTextFieldWidth());
         textR.height = Math.ceil(_loc15_.getTextFieldHeight());
      }
      var _loc6_ = !(_loc10_ || icon == null) ? textIconGap : 0;
      var _loc11_;
      if(!_loc10_)
      {
         if(horizontalTextPosition == CENTER)
         {
            _loc11_ = viewR.width;
         }
         else
         {
            _loc11_ = viewR.width - (iconR.width + _loc6_);
         }
         if(textR.width > _loc11_)
         {
            text = layoutTextWidth(text,textR,_loc11_,_loc14_);
         }
      }
      if(verticalTextPosition == TOP)
      {
         if(horizontalTextPosition != CENTER)
         {
            textR.y = 0;
         }
         else
         {
            textR.y = - (textR.height + _loc6_);
         }
      }
      else if(verticalTextPosition == CENTER)
      {
         textR.y = iconR.height / 2 - textR.height / 2;
      }
      else if(horizontalTextPosition != CENTER)
      {
         textR.y = iconR.height - textR.height;
      }
      else
      {
         textR.y = iconR.height + _loc6_;
      }
      if(horizontalTextPosition == LEFT)
      {
         textR.x = - (textR.width + _loc6_);
      }
      else if(horizontalTextPosition == CENTER)
      {
         textR.x = iconR.width / 2 - textR.width / 2;
      }
      else
      {
         textR.x = iconR.width + _loc6_;
      }
      var _loc9_ = Math.min(iconR.x,textR.x);
      var _loc16_ = Math.max(iconR.x + iconR.width,textR.x + textR.width) - _loc9_;
      var _loc8_ = Math.min(iconR.y,textR.y);
      var _loc13_ = Math.max(iconR.y + iconR.height,textR.y + textR.height) - _loc8_;
      var _loc5_ = 0;
      var _loc4_ = 0;
      if(verticalAlignment == TOP)
      {
         _loc4_ = viewR.y - _loc8_;
      }
      else if(verticalAlignment == CENTER)
      {
         _loc4_ = viewR.y + viewR.height / 2 - (_loc8_ + _loc13_ / 2);
      }
      else
      {
         _loc4_ = viewR.y + viewR.height - (_loc8_ + _loc13_);
      }
      if(horizontalAlignment == LEFT)
      {
         _loc5_ = viewR.x - _loc9_;
      }
      else if(horizontalAlignment == RIGHT)
      {
         _loc5_ = viewR.x + viewR.width - (_loc9_ + _loc16_);
      }
      else
      {
         _loc5_ = viewR.x + viewR.width / 2 - (_loc9_ + _loc16_ / 2);
      }
      textR.x += _loc5_;
      textR.y += _loc4_;
      iconR.x += _loc5_;
      iconR.y += _loc4_;
      return text;
   }
   static function charWidth(atf, ch)
   {
      return atf.getTextExtent(ch).getWidth();
   }
   static function computeStringWidth(atf, str)
   {
      return atf.getTextExtent(str).getTextFieldWidth();
   }
   static function computeStringHeight(atf, str)
   {
      return atf.getTextExtent(str).getTextFieldHeight();
   }
   static function layoutTextWidth(text, textR, availTextWidth, tf)
   {
      if(textR.width <= availTextWidth)
      {
         return text;
      }
      var _loc8_ = "...";
      var _loc12_ = Math.round(computeStringWidth(tf,_loc8_));
      if(_loc12_ > availTextWidth)
      {
         _loc12_ = Math.round(computeStringWidth(tf,".."));
         if(_loc12_ > availTextWidth)
         {
            text = ".";
            textR.width = Math.round(computeStringWidth(tf,"."));
            if(textR.width > availTextWidth)
            {
               textR.width = 0;
               text = "";
            }
         }
         else
         {
            text = "..";
            textR.width = _loc12_;
         }
         return text;
      }
      var _loc14_;
      var _loc9_ = _loc12_;
      var _loc13_ = text.length;
      var _loc2_ = 0;
      var _loc10_ = _loc13_;
      var _loc4_;
      var _loc3_;
      var _loc1_;
      while(_loc2_ < _loc10_)
      {
         _loc4_ = _loc2_ + Math.floor((_loc10_ - _loc2_) / 2);
         _loc3_ = text.substring(0,_loc4_);
         _loc1_ = Math.ceil(_loc9_ + computeStringWidth(tf,_loc3_));
         if(_loc2_ == _loc4_ - 1 && _loc2_ > 0)
         {
            if(_loc1_ > availTextWidth)
            {
               _loc3_ = text.substring(0,_loc2_);
               textR.width = Math.ceil(_loc9_ + computeStringWidth(tf,text.substring(0,_loc2_)));
            }
            else
            {
               textR.width = _loc1_;
            }
            return _loc3_ + _loc8_;
         }
         if(_loc4_ <= 1)
         {
            if(_loc1_ <= availTextWidth)
            {
               textR.width = _loc1_;
               return _loc3_ + _loc8_;
            }
            textR.width = _loc9_;
            return _loc8_;
         }
         if(_loc1_ < availTextWidth)
         {
            _loc2_ = _loc4_;
         }
         else
         {
            if(_loc1_ <= availTextWidth)
            {
               text = _loc3_ + _loc8_;
               textR.width = _loc1_;
               return text;
            }
            _loc10_ = _loc4_;
         }
      }
      textR.width = _loc9_;
      return "";
   }
   static function layoutText(f, text, verticalAlignment, horizontalAlignment, viewR, textR)
   {
      var _loc4_ = f.getASTextFormat();
      var _loc5_ = text == null || text == "";
      var _loc6_;
      if(_loc5_)
      {
         textR.width = textR.height = 0;
      }
      else
      {
         _loc6_ = _loc4_.getTextExtent(text);
         textR.width = Math.ceil(_loc6_.getTextFieldWidth());
         textR.height = Math.ceil(_loc6_.getTextFieldHeight());
      }
      var _loc7_;
      if(!_loc5_)
      {
         _loc7_ = viewR.width;
         if(textR.width > _loc7_)
         {
            text = layoutTextWidth(text,textR,_loc7_,_loc4_);
         }
      }
      if(horizontalAlignment == CENTER)
      {
         textR.x = viewR.x + (viewR.width - textR.width) / 2;
      }
      else if(horizontalAlignment == RIGHT)
      {
         textR.x = viewR.x + (viewR.width - textR.width);
      }
      else
      {
         textR.x = viewR.x;
      }
      if(verticalAlignment == CENTER)
      {
         textR.y = viewR.y + (viewR.height - textR.height) / 2;
      }
      else if(verticalAlignment == BOTTOM)
      {
         textR.y = viewR.y + (viewR.height - textR.height);
      }
      else
      {
         textR.y = viewR.y;
      }
      return text;
   }
   static function fixContainerInheritance(instance)
   {
      var _loc1_ = instance;
      while(_loc1_.__proto__.__proto__ != null)
      {
         if(_loc1_.__proto__ instanceof org.aswing.Container)
         {
            return undefined;
         }
         _loc1_ = _loc1_.__proto__;
      }
      _loc1_.__proto__ = org.aswing.Container.prototype;
   }
}
