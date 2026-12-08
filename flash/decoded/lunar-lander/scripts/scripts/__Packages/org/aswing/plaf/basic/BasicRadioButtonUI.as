class org.aswing.plaf.basic.BasicRadioButtonUI extends org.aswing.plaf.basic.BasicToggleButtonUI
{
   var defaultIcon;
   var defaults_radiobutton_initialized;
   var fillBackGround;
   var getBottomTextField;
   var getButtonMinimumSize;
   var getButtonPreferredSize;
   var getTopTextField;
   var paintFocusIfItsFocusOwner;
   var paintText;
   var setJustPaintedIcon;
   var unistallLastPaintIcon;
   static var iconRect;
   static var radioButtonUI;
   static var textRect;
   static var viewRect;
   static var propertyPrefix = "RadioButton.";
   function BasicRadioButtonUI()
   {
      super();
      this.defaults_radiobutton_initialized = false;
      checkRectsForCountLayout();
   }
   static function createInstance(c)
   {
      if(radioButtonUI == null)
      {
         radioButtonUI = new org.aswing.plaf.basic.BasicRadioButtonUI();
      }
      return radioButtonUI;
   }
   function getPropertyPrefix()
   {
      return propertyPrefix;
   }
   function installDefaults(b)
   {
      super.installDefaults(b);
      if(!this.defaults_radiobutton_initialized)
      {
         this.defaultIcon = org.aswing.UIManager.getIcon(this.getPropertyPrefix() + "icon");
         this.defaults_radiobutton_initialized = true;
      }
      org.aswing.LookAndFeel.installBasicProperties(b,this.getPropertyPrefix());
   }
   function uninstallDefaults(b)
   {
      super.uninstallDefaults(b);
      this.defaults_radiobutton_initialized = false;
   }
   function getDefaultIcon()
   {
      return this.defaultIcon;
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
      var _loc2_ = org.aswing.AbstractButton(c);
      var _loc4_ = _loc2_.getModel();
      this.paintBackGround(_loc2_,g,r);
      this.paintFocusIfItsFocusOwner(c);
      var _loc6_ = _loc2_.getMargin();
      if(_loc6_ != null)
      {
         r = _loc6_.getInsideBounds(r);
      }
      viewRect.setRect(r);
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      var _loc3_ = _loc2_.getIcon();
      var _loc5_ = org.aswing.ASWingUtils.layoutCompoundLabel(c.getFont(),_loc2_.getText(),_loc3_ == null ? this.getDefaultIcon() : _loc3_,_loc2_.getVerticalAlignment(),_loc2_.getHorizontalAlignment(),_loc2_.getVerticalTextPosition(),_loc2_.getHorizontalTextPosition(),viewRect,iconRect,textRect,_loc2_.getText() != null ? _loc2_.getIconTextGap() : 0);
      if(_loc3_ != null)
      {
         if(!_loc4_.isEnabled())
         {
            if(_loc4_.isSelected())
            {
               _loc3_ = _loc2_.getDisabledSelectedIcon();
            }
            else
            {
               _loc3_ = _loc2_.getDisabledIcon();
            }
         }
         else if(_loc4_.isPressed())
         {
            _loc3_ = _loc2_.getPressedIcon();
            if(_loc3_ == null)
            {
               _loc3_ = _loc2_.getSelectedIcon();
            }
         }
         else if(_loc4_.isSelected())
         {
            if(_loc2_.isRollOverEnabled() && _loc4_.isRollOver())
            {
               _loc3_ = _loc2_.getRollOverSelectedIcon();
               if(_loc3_ == null)
               {
                  _loc3_ = _loc2_.getSelectedIcon();
               }
            }
            else
            {
               _loc3_ = _loc2_.getSelectedIcon();
            }
         }
         else if(_loc2_.isRollOverEnabled() && _loc4_.isRollOver())
         {
            _loc3_ = _loc2_.getRollOverIcon();
         }
         if(_loc3_ == null)
         {
            _loc3_ = _loc2_.getIcon();
         }
      }
      else
      {
         _loc3_ = this.getDefaultIcon();
      }
      this.unistallLastPaintIcon(_loc2_,_loc3_);
      _loc3_.paintIcon(_loc2_,g,iconRect.x,iconRect.y);
      this.setJustPaintedIcon(_loc2_,_loc3_);
      if(_loc5_ != null && _loc5_ != "")
      {
         this.paintText(_loc2_,textRect,_loc5_);
      }
      else
      {
         this.getTopTextField(_loc2_).text = "";
         this.getBottomTextField(_loc2_).text = "";
      }
   }
   function paintBackGround(c, g, b)
   {
      if(c.isOpaque())
      {
         this.fillBackGround(c,g,b);
      }
   }
   function getPreferredSize(c)
   {
      var _loc2_ = org.aswing.AbstractButton(c);
      var _loc3_ = _loc2_.getIcon();
      if(_loc3_ == null)
      {
         _loc3_ = this.getDefaultIcon();
      }
      var _loc4_ = _loc2_.getText();
      return this.getButtonPreferredSize(_loc2_,_loc3_,_loc4_);
   }
   function getMinimumSize(c)
   {
      var _loc2_ = org.aswing.AbstractButton(c);
      var _loc3_ = _loc2_.getIcon();
      if(_loc3_ == null)
      {
         _loc3_ = this.getDefaultIcon();
      }
      var _loc4_ = _loc2_.getText();
      return this.getButtonMinimumSize(_loc2_,_loc3_,_loc4_);
   }
}
