class org.aswing.plaf.basic.BasicProgressBarUI extends org.aswing.plaf.ProgressBarUI
{
   var stateListener;
   var stringText;
   function BasicProgressBarUI()
   {
      super();
   }
   function installUI(c)
   {
      this.installDefaults(org.aswing.overflow.JProgressBar(c));
      this.installListeners(org.aswing.overflow.JProgressBar(c));
   }
   function uninstallUI(c)
   {
      this.uninstallDefaults(org.aswing.overflow.JProgressBar(c));
      this.uninstallListeners(org.aswing.overflow.JProgressBar(c));
      this.stringText.removeTextField();
   }
   function installDefaults(s)
   {
      org.aswing.LookAndFeel.installColorsAndFont(s,"ProgressBar.background","ProgressBar.foreground","ProgressBar.font");
      org.aswing.LookAndFeel.installBasicProperties(s,"ProgressBar.");
      org.aswing.LookAndFeel.installBorder(s,"ProgressBar.border");
      if(s.getIcon() === undefined || s.getIcon() instanceof org.aswing.plaf.UIResource)
      {
         s.setIcon(org.aswing.UIManager.getIcon("ProgressBar.icon"));
      }
   }
   function uninstallDefaults(s)
   {
      org.aswing.LookAndFeel.uninstallBorder(s);
      if(s.getIcon() instanceof org.aswing.plaf.UIResource)
      {
         s.setIcon(undefined);
      }
   }
   function installListeners(s)
   {
      this.stateListener = s.addChangeListener(this.__stateChanged,this);
   }
   function uninstallListeners(s)
   {
      s.removeEventListener(this.stateListener);
   }
   function create(c)
   {
      this.stringText = c.createTextField("p_text");
   }
   function __stateChanged(source)
   {
      source.repaint();
   }
   function paint(c, g, b)
   {
      super.paint(c,g,b);
      var _loc4_ = org.aswing.overflow.JProgressBar(c);
      _loc4_.getIcon().paintIcon(c,g,b.x,b.y);
      if(_loc4_.getString() != null && _loc4_.getString().length > 0)
      {
         this.stringText.text = _loc4_.getString();
         org.aswing.ASWingUtils.applyTextFontAndColor(this.stringText,_loc4_.getFont(),_loc4_.getForeground());
         if(_loc4_.getOrientation() == org.aswing.overflow.JProgressBar.VERTICAL)
         {
            this.stringText._rotation = -90;
            this.stringText._x = Math.round(b.x + (b.width - this.stringText._width) / 2);
            this.stringText._y = Math.round(b.y + (b.height - this.stringText._height) / 2 + this.stringText._height);
         }
         else
         {
            this.stringText._rotation = 0;
            this.stringText._x = Math.round(b.x + (b.width - this.stringText._width) / 2);
            this.stringText._y = Math.round(b.y + (b.height - this.stringText._height) / 2);
         }
      }
      else
      {
         this.stringText.text = "";
      }
   }
   function getPreferredSize(c)
   {
      var _loc3_ = org.aswing.overflow.JProgressBar(c);
      var _loc2_;
      if(_loc3_.getOrientation() == org.aswing.overflow.JProgressBar.VERTICAL)
      {
         _loc2_ = this.getPreferredInnerVertical();
      }
      else
      {
         _loc2_ = this.getPreferredInnerHorizontal();
      }
      var _loc4_;
      if(_loc3_.getString() != null)
      {
         _loc4_ = c.getFont().getASTextFormat().getTextExtent(_loc3_.getString());
         if(_loc3_.getOrientation() == org.aswing.overflow.JProgressBar.VERTICAL)
         {
            _loc2_.width = Math.max(_loc2_.width,_loc4_.getTextFieldHeight());
            _loc2_.height = Math.max(_loc2_.height,_loc4_.getTextFieldWidth());
         }
         else
         {
            _loc2_.width = Math.max(_loc2_.width,_loc4_.getTextFieldWidth());
            _loc2_.height = Math.max(_loc2_.height,_loc4_.getTextFieldHeight());
         }
      }
      return _loc3_.getInsets().getOutsideSize(_loc2_);
   }
   function getMaximumSize(c)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
   function getMinimumSize(c)
   {
      return c.getInsets().getOutsideSize(new org.aswing.geom.Dimension(1,1));
   }
   function getPreferredInnerHorizontal()
   {
      return new org.aswing.geom.Dimension(80,12);
   }
   function getPreferredInnerVertical()
   {
      return new org.aswing.geom.Dimension(12,80);
   }
}
