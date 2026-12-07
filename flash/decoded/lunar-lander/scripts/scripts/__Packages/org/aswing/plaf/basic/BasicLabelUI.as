class org.aswing.plaf.basic.BasicLabelUI extends org.aswing.plaf.LabelUI
{
   var bottomTextFieldMap;
   var lastPaintedIconMap;
   var topTextFieldMap;
   static var iconRect;
   static var labelUI;
   static var textRect;
   static var viewRect;
   static var propertyPrefix = "Label.";
   function BasicLabelUI()
   {
      super();
      this.lastPaintedIconMap = new org.aswing.util.HashMap();
      this.topTextFieldMap = new org.aswing.util.HashMap();
      this.bottomTextFieldMap = new org.aswing.util.HashMap();
      checkRectsForCountLayout();
   }
   static function createInstance(c)
   {
      if(labelUI == null)
      {
         labelUI = new org.aswing.plaf.basic.BasicLabelUI();
      }
      return labelUI;
   }
   function getPropertyPrefix()
   {
      return propertyPrefix;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.JLabel(c);
      this.installDefaults(_loc2_);
      this.installListeners(_loc2_);
   }
   function installDefaults(b)
   {
      var _loc2_ = this.getPropertyPrefix();
      org.aswing.LookAndFeel.installColorsAndFont(b,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(b,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(b,_loc2_);
   }
   function installListeners(b)
   {
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.JLabel(c);
      this.uninstallDefaults(_loc2_);
      this.uninstallListeners(_loc2_);
      this.removeMCs(_loc2_);
      this.lastPaintedIconMap.remove(c.getID());
      this.topTextFieldMap.remove(c.getID());
      this.bottomTextFieldMap.remove(c.getID());
   }
   function uninstallDefaults(b)
   {
      org.aswing.LookAndFeel.uninstallBorder(b);
   }
   function uninstallListeners(b)
   {
   }
   function removeMCs(c)
   {
      this.getTopTextField(c).removeTextField();
      this.getBottomTextField(c).removeTextField();
   }
   function create(c)
   {
      var _loc3_ = c.createTextField("t_text");
      var _loc4_ = c.createTextField("b_text");
      this.topTextFieldMap.put(c.getID(),_loc3_);
      this.bottomTextFieldMap.put(c.getID(),_loc4_);
      c.setFontValidated(false);
   }
   function getTopTextField(c)
   {
      return TextField(this.topTextFieldMap["get"](c.getID()));
   }
   function getBottomTextField(c)
   {
      return TextField(this.bottomTextFieldMap["get"](c.getID()));
   }
   static function checkRectsForCountLayout()
   {
      if(viewRect == null)
      {
         viewRect = new org.aswing.geom.Rectangle();
         textRect = new org.aswing.geom.Rectangle();
         iconRect = new org.aswing.geom.Rectangle();
      }
   }
   function paint(c, g, r)
   {
      super.paint(c,g,r);
      var _loc3_ = org.aswing.JLabel(c);
      viewRect.setRect(r);
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      var _loc4_ = org.aswing.ASWingUtils.layoutCompoundLabel(c.getFont(),_loc3_.getText(),_loc3_.getIcon(),_loc3_.getVerticalAlignment(),_loc3_.getHorizontalAlignment(),_loc3_.getVerticalTextPosition(),_loc3_.getHorizontalTextPosition(),viewRect,iconRect,textRect,_loc3_.getText() != null ? _loc3_.getIconTextGap() : 0);
      this.paintIcon(_loc3_,g,iconRect);
      if(_loc4_ != null && _loc4_ != "")
      {
         this.paintText(_loc3_,textRect,_loc4_);
      }
      else
      {
         this.getTopTextField(_loc3_).text = "";
         this.getBottomTextField(_loc3_).text = "";
      }
   }
   function paintText(b, textRect, text)
   {
      var _loc3_ = b.getFont();
      var _loc4_;
      if(b.isEnabled())
      {
         this.paintTextField(b,textRect,this.getTopTextField(b),text,_loc3_,b.getForeground());
         this.getBottomTextField(b)._visible = false;
      }
      else
      {
         this.getBottomTextField(b)._visible = true;
         this.paintTextField(b,textRect,this.getTopTextField(b),text,_loc3_,b.getBackground().darker());
         _loc4_ = new org.aswing.geom.Rectangle(textRect);
         _loc4_.x++;
         _loc4_.y++;
         b.setFontValidated(false);
         this.paintTextField(b,_loc4_,this.getBottomTextField(b),text,_loc3_,b.getBackground().brighter());
      }
   }
   function paintTextField(b, tRect, textField, text, font, color)
   {
      if(textField.text != text)
      {
         textField.text = text;
      }
      if(!b.isFontValidated())
      {
         org.aswing.ASWingUtils.applyTextFont(textField,font);
         b.setFontValidated(true);
      }
      org.aswing.ASWingUtils.applyTextColor(textField,color);
      textField._x = tRect.x;
      textField._y = tRect.y;
   }
   function paintIcon(b, g, iconRect)
   {
      var _loc3_ = b.getIcon();
      if(_loc3_ == null)
      {
         this.unistallLastPaintIcon(b,_loc3_);
         return undefined;
      }
      if(!b.isEnabled())
      {
         if(b.getDisabledIcon() != null)
         {
            _loc3_ = b.getDisabledIcon();
         }
      }
      this.unistallLastPaintIcon(b,_loc3_);
      _loc3_.paintIcon(b,g,iconRect.x,iconRect.y);
      this.setJustPaintedIcon(b,_loc3_);
   }
   function unistallLastPaintIcon(b, currentIcon)
   {
      var _loc2_ = org.aswing.Icon(this.lastPaintedIconMap["get"](b.getID()));
      if(_loc2_ != currentIcon)
      {
         _loc2_.uninstallIcon(b);
      }
   }
   function setJustPaintedIcon(b, ic)
   {
      this.lastPaintedIconMap.put(b.getID(),ic);
   }
   function getLabelPreferredSize(b, icon, text)
   {
      viewRect.setRect(0,0,100000,100000);
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      org.aswing.ASWingUtils.layoutCompoundLabel(b.getFont(),text,icon,b.getVerticalAlignment(),b.getHorizontalAlignment(),b.getVerticalTextPosition(),b.getHorizontalTextPosition(),viewRect,iconRect,textRect,b.getText() != null ? b.getIconTextGap() : 0);
      var _loc3_ = iconRect.union(textRect);
      var _loc2_ = _loc3_.getSize();
      _loc2_ = b.getInsets().getOutsideSize(_loc2_);
      return _loc2_;
   }
   function getPreferredSize(c)
   {
      var _loc2_ = org.aswing.JLabel(c);
      var _loc4_ = _loc2_.getIcon();
      var _loc3_ = _loc2_.getText();
      return this.getLabelPreferredSize(_loc2_,_loc4_,_loc3_);
   }
   function getMinimumSize(c)
   {
      return new org.aswing.geom.Dimension(0,0);
   }
   function getMaximumSize(c)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
}
