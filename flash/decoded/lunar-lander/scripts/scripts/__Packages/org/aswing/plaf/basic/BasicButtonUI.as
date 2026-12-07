class org.aswing.plaf.basic.BasicButtonUI extends org.aswing.plaf.ButtonUI
{
   var bottomTextFieldMap;
   var defaultTextShiftOffset;
   var defaults_initialized;
   var lastPaintedIconMap;
   var listenerMap;
   var shiftOffset;
   var topTextFieldMap;
   static var buttonUI;
   static var iconRect;
   static var textRect;
   static var viewRect;
   static var propertyPrefix = "Button.";
   function BasicButtonUI()
   {
      super();
      this.shiftOffset = 0;
      this.defaultTextShiftOffset = 0;
      this.defaults_initialized = false;
      this.listenerMap = new org.aswing.util.HashMap();
      this.lastPaintedIconMap = new org.aswing.util.HashMap();
      this.topTextFieldMap = new org.aswing.util.HashMap();
      this.bottomTextFieldMap = new org.aswing.util.HashMap();
      checkRectsForCountLayout();
   }
   static function createInstance(c)
   {
      if(buttonUI == null)
      {
         buttonUI = new org.aswing.plaf.basic.BasicButtonUI();
      }
      return buttonUI;
   }
   function getPropertyPrefix()
   {
      return propertyPrefix;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.AbstractButton(c);
      this.installDefaults(_loc2_);
      this.installListeners(_loc2_);
   }
   function installDefaults(b)
   {
      var _loc2_ = this.getPropertyPrefix();
      if(!this.defaults_initialized)
      {
         this.defaultTextShiftOffset = org.aswing.UIManager.getNumber(_loc2_ + "textShiftOffset");
         this.defaults_initialized = true;
      }
      if(b.getMargin() === undefined || b.getMargin() instanceof org.aswing.plaf.UIResource)
      {
         b.setMargin(org.aswing.UIManager.getInsets(_loc2_ + "margin"));
      }
      org.aswing.LookAndFeel.installColorsAndFont(b,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(b,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(b,_loc2_);
      this.setTextShiftOffset();
   }
   function installListeners(b)
   {
      var _loc2_ = this.createButtonListener(b);
      if(_loc2_ != null)
      {
         this.listenerMap.put(b.getID(),_loc2_);
         b.addEventListener(_loc2_);
      }
   }
   function createButtonListener(b)
   {
      var _loc2_ = new Object();
      _loc2_[org.aswing.AbstractButton.ON_STATE_CHANGED] = org.aswing.util.Delegate.create(this,this.__onStateChanged);
      _loc2_[org.aswing.AbstractButton.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__onKeyDown);
      _loc2_[org.aswing.AbstractButton.ON_KEY_UP] = org.aswing.util.Delegate.create(this,this.__onKeyUp);
      return _loc2_;
   }
   function __onStateChanged(source)
   {
      source.paintImmediately();
   }
   function __onKeyDown(source)
   {
      if(!source.isEnabled())
      {
         return undefined;
      }
      var _loc1_ = source;
      var _loc2_ = _loc1_.getModel();
      if(Key.getCode() == 32 && !(_loc2_.isRollOver() && _loc2_.isPressed()))
      {
         org.aswing.FocusManager.getCurrentManager().setTraversing(true);
         _loc1_.getModel().setRollOver(true);
         _loc1_.getModel().setPressed(true);
      }
   }
   function __onKeyUp(source)
   {
      if(!source.isEnabled())
      {
         return undefined;
      }
      var _loc1_ = source;
      if(Key.getCode() == 32)
      {
         org.aswing.FocusManager.getCurrentManager().setTraversing(true);
         _loc1_.getModel().setReleased(true);
         _loc1_.fireActionEvent();
         _loc1_.getModel().setRollOver(false);
      }
   }
   function uninstallUI(c)
   {
      var _loc3_ = org.aswing.AbstractButton(c);
      this.uninstallDefaults(_loc3_);
      this.uninstallListeners(_loc3_);
      this.removeMCs(_loc3_);
      this.listenerMap.remove(c.getID());
      this.lastPaintedIconMap.remove(c.getID());
      this.topTextFieldMap.remove(c.getID());
      this.bottomTextFieldMap.remove(c.getID());
   }
   function uninstallDefaults(b)
   {
      org.aswing.LookAndFeel.uninstallBorder(b);
      this.defaults_initialized = false;
   }
   function uninstallListeners(b)
   {
      b.removeEventListener(this.listenerMap.remove(b.getID()));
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
      var _loc3_ = org.aswing.AbstractButton(c);
      var _loc5_ = _loc3_.getMargin();
      if(_loc5_ != null)
      {
         r = _loc5_.getInsideBounds(r);
      }
      viewRect.setRect(r);
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      var _loc4_ = org.aswing.ASWingUtils.layoutCompoundLabel(c.getFont(),_loc3_.getText(),_loc3_.getIcon(),_loc3_.getVerticalAlignment(),_loc3_.getHorizontalAlignment(),_loc3_.getVerticalTextPosition(),_loc3_.getHorizontalTextPosition(),viewRect,iconRect,textRect,_loc3_.getText() != null ? _loc3_.getIconTextGap() : 0);
      this.paintIcon(_loc3_,g,iconRect);
      if(_loc4_ != null && _loc4_ != "")
      {
         if(_loc3_.getModel().isPressed())
         {
            textRect.x += this.getTextShiftOffset();
            textRect.y += this.getTextShiftOffset();
         }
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
      var _loc6_ = b.getModel();
      var _loc3_ = b.getFont();
      var _loc4_;
      if(_loc6_.isEnabled())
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
      var _loc4_ = b.getModel();
      var _loc5_ = b.getIcon();
      var _loc3_ = null;
      if(_loc5_ == null)
      {
         this.unistallLastPaintIcon(b,_loc5_);
         return undefined;
      }
      if(!_loc4_.isEnabled())
      {
         if(_loc4_.isSelected())
         {
            _loc3_ = b.getDisabledSelectedIcon();
         }
         else
         {
            _loc3_ = b.getDisabledIcon();
         }
      }
      else if(_loc4_.isPressed())
      {
         _loc3_ = b.getPressedIcon();
         if(_loc3_ != null)
         {
         }
      }
      else if(_loc4_.isRollOver() && b.isRollOverEnabled())
      {
         if(_loc4_.isSelected())
         {
            _loc3_ = b.getRollOverSelectedIcon();
         }
         else
         {
            _loc3_ = b.getRollOverIcon();
         }
      }
      else if(_loc4_.isSelected())
      {
         _loc3_ = b.getSelectedIcon();
      }
      if(_loc3_ != null)
      {
         _loc5_ = _loc3_;
      }
      this.unistallLastPaintIcon(b,_loc5_);
      if(_loc4_.isPressed())
      {
         _loc5_.paintIcon(b,g,iconRect.x + this.getTextShiftOffset(),iconRect.y + this.getTextShiftOffset());
      }
      else
      {
         _loc5_.paintIcon(b,g,iconRect.x,iconRect.y);
      }
      this.setJustPaintedIcon(b,_loc5_);
   }
   function paintBackGround(com, g, b)
   {
      super.paintBackGround(com,g,b);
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
   function clearTextShiftOffset()
   {
      this.shiftOffset = 0;
   }
   function setTextShiftOffset()
   {
      this.shiftOffset = this.defaultTextShiftOffset;
   }
   function getTextShiftOffset()
   {
      return this.shiftOffset;
   }
   function getButtonPreferredSize(b, icon, text)
   {
      viewRect.setRect(0,0,100000,100000);
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      org.aswing.ASWingUtils.layoutCompoundLabel(b.getFont(),text,icon,b.getVerticalAlignment(),b.getHorizontalAlignment(),b.getVerticalTextPosition(),b.getHorizontalTextPosition(),viewRect,iconRect,textRect,b.getText() != null ? b.getIconTextGap() : 0);
      var _loc2_;
      var _loc3_;
      if(icon == null)
      {
         _loc2_ = textRect.getSize();
      }
      else if(b.getText() == null || b.getText() == "")
      {
         _loc2_ = iconRect.getSize();
      }
      else
      {
         _loc3_ = iconRect.union(textRect);
         _loc2_ = _loc3_.getSize();
      }
      _loc2_ = b.getInsets().getOutsideSize(_loc2_);
      if(b.getMargin() != null)
      {
         _loc2_ = b.getMargin().getOutsideSize(_loc2_);
      }
      return _loc2_;
   }
   function getButtonMinimumSize(b, icon, text)
   {
      var _loc1_ = b.getInsets().getOutsideSize();
      if(b.getMargin() != null)
      {
         _loc1_ = b.getMargin().getOutsideSize(_loc1_);
      }
      return _loc1_;
   }
   function getPreferredSize(c)
   {
      var _loc2_ = org.aswing.AbstractButton(c);
      var _loc4_ = _loc2_.getIcon();
      var _loc3_ = _loc2_.getText();
      return this.getButtonPreferredSize(_loc2_,_loc4_,_loc3_);
   }
   function getMinimumSize(c)
   {
      var _loc2_ = org.aswing.AbstractButton(c);
      var _loc4_ = _loc2_.getIcon();
      var _loc3_ = _loc2_.getText();
      return this.getButtonMinimumSize(_loc2_,_loc4_,_loc3_);
   }
   function getMaximumSize(c)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
}
