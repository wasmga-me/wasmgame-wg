class org.aswing.JLabel extends org.aswing.Component
{
   var disabledIcon;
   var horizontalAlignment;
   var horizontalTextPosition;
   var icon;
   var iconTextGap;
   var invalidate;
   var isEnabled;
   var repaint;
   var revalidate;
   var setName;
   var text;
   var uninstallIconWhenNextPaint;
   var verticalAlignment;
   var verticalTextPosition;
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   static var HORIZONTAL = org.aswing.ASWingConstants.HORIZONTAL;
   static var VERTICAL = org.aswing.ASWingConstants.VERTICAL;
   function JLabel(text, icon, horizontalAlignment)
   {
      super();
      this.setName("JLabel");
      this.verticalAlignment = CENTER;
      this.horizontalAlignment = CENTER;
      this.verticalTextPosition = CENTER;
      this.horizontalTextPosition = RIGHT;
      this.iconTextGap = 4;
      if(text == null && icon != null)
      {
         this.icon = org.aswing.Icon(icon);
         if(horizontalAlignment != undefined)
         {
            this.horizontalAlignment = horizontalAlignment;
         }
      }
      else if(horizontalAlignment != undefined)
      {
         this.horizontalAlignment = horizontalAlignment;
         this.text = org.aswing.util.StringUtils.castString(text);
         this.icon = org.aswing.Icon(icon);
      }
      else if(text instanceof org.aswing.Icon)
      {
         this.text = null;
         this.icon = org.aswing.Icon(text);
         if(icon != undefined)
         {
            this.horizontalAlignment = Number(icon);
         }
      }
      else
      {
         this.text = org.aswing.util.StringUtils.castString(text);
         if(icon != undefined)
         {
            if(icon instanceof org.aswing.Icon)
            {
               this.icon = org.aswing.Icon(icon);
            }
            else
            {
               this.horizontalAlignment = Number(icon);
            }
         }
      }
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.LabelUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "LabelUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicLabelUI;
   }
   function setContent(text, icon)
   {
      if(this.text != text)
      {
         this.text = text;
      }
      if(this.icon != icon)
      {
         this.uninstallIconWhenNextPaint(this.icon);
         this.icon = icon;
      }
      this.repaint();
      this.invalidate();
   }
   function setText(text)
   {
      if(this.text != text)
      {
         this.text = text;
         this.repaint();
         this.invalidate();
      }
   }
   function getText()
   {
      return this.text;
   }
   function setIcon(icon)
   {
      if(this.icon != icon)
      {
         this.uninstallIconWhenNextPaint(this.icon);
         this.icon = icon;
         this.repaint();
         this.invalidate();
      }
   }
   function getIcon()
   {
      return this.icon;
   }
   function getDisabledIcon()
   {
      if(this.disabledIcon == null)
      {
         if(this.icon != null)
         {
            this.disabledIcon = new org.aswing.overflow.GrayFilteredIcon(this.icon);
         }
      }
      return this.disabledIcon;
   }
   function setDisabledIcon(disabledIcon)
   {
      var _loc2_ = this.disabledIcon;
      this.disabledIcon = disabledIcon;
      if(disabledIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(!this.isEnabled())
         {
            this.repaint();
            this.invalidate();
         }
      }
   }
   function getVerticalAlignment()
   {
      return this.verticalAlignment;
   }
   function setVerticalAlignment(alignment)
   {
      if(alignment == this.verticalAlignment)
      {
         return undefined;
      }
      this.verticalAlignment = alignment;
      this.repaint();
   }
   function getHorizontalAlignment()
   {
      return this.horizontalAlignment;
   }
   function setHorizontalAlignment(alignment)
   {
      if(alignment == this.horizontalAlignment)
      {
         return undefined;
      }
      this.horizontalAlignment = alignment;
      this.repaint();
   }
   function getVerticalTextPosition()
   {
      return this.verticalTextPosition;
   }
   function setVerticalTextPosition(textPosition)
   {
      if(textPosition == this.verticalTextPosition)
      {
         return undefined;
      }
      this.verticalTextPosition = textPosition;
      this.repaint();
   }
   function getHorizontalTextPosition()
   {
      return this.horizontalTextPosition;
   }
   function setHorizontalTextPosition(textPosition)
   {
      if(textPosition == this.horizontalTextPosition)
      {
         return undefined;
      }
      this.horizontalTextPosition = textPosition;
      this.repaint();
   }
   function getIconTextGap()
   {
      return this.iconTextGap;
   }
   function setIconTextGap(iconTextGap)
   {
      var _loc2_ = this.iconTextGap;
      this.iconTextGap = iconTextGap;
      if(iconTextGap != _loc2_)
      {
         this.revalidate();
         this.repaint();
      }
   }
}
