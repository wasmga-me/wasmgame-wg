class org.aswing.JTextArea extends org.aswing.JTextComponent implements org.aswing.Viewportable
{
   var addEventListener;
   var applyBoundsToText;
   var applyPropertiesToText;
   var columns;
   var displayable;
   var fireStateChanged;
   var getCSS;
   var getColumnWidth;
   var getHeight;
   var getHeightMargin;
   var getInsets;
   var getInternalFocusObj;
   var getPaintBounds;
   var getRowHeight;
   var getTextField;
   var getTextFieldAutoSizedSize;
   var getWidthMargin;
   var horizontalBlockIncrement;
   var horizontalUnitIncrement;
   var invalidateTextFieldAutoSizeToCountPrefferedSize;
   var isHtml;
   var multiline;
   var needResumeSelection;
   var repaint;
   var revalidate;
   var rows;
   var setName;
   var setSize;
   var setUI;
   var startWaitToResumeTheSelectionNextTime;
   var text;
   var verticalBlockIncrement;
   var verticalUnitIncrement;
   var viewPos;
   var viewportSizeTesting;
   var wordWrap;
   static var ON_STATE_CHANGED = "onStateChanged";
   function JTextArea(text, rows, columns)
   {
      super();
      this.setName("JTextArea");
      this.text = text != undefined ? text : "";
      this.viewPos = new org.aswing.geom.Point();
      this.setRows(rows);
      this.setColumns(columns);
      this.wordWrap = false;
      this.multiline = true;
      this.viewportSizeTesting = false;
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.TextUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "TextAreaUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicTextAreaUI;
   }
   function setWordWrap(wrap)
   {
      if(this.wordWrap != wrap)
      {
         this.wordWrap = wrap;
         if(this.getTextField() != null)
         {
            this.getTextField().wordWrap = wrap;
         }
         else
         {
            this.repaint();
         }
         this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         this.revalidate();
      }
   }
   function isWordWrap()
   {
      return this.wordWrap;
   }
   function setColumns(columns)
   {
      if(columns == undefined)
      {
         columns = 0;
      }
      if(columns < 0)
      {
         columns = 0;
      }
      if(this.columns != columns)
      {
         this.columns = columns;
         if(this.isWordWrap())
         {
            this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         }
         if(this.displayable)
         {
            this.revalidate();
         }
      }
   }
   function getColumns()
   {
      return this.columns;
   }
   function setRows(rows)
   {
      if(rows == undefined)
      {
         rows = 0;
      }
      if(rows < 0)
      {
         rows = 0;
      }
      if(this.rows != rows)
      {
         this.rows = rows;
         if(this.isWordWrap())
         {
            this.invalidateTextFieldAutoSizeToCountPrefferedSize();
         }
         if(this.displayable)
         {
            this.revalidate();
         }
      }
   }
   function getRows()
   {
      return this.rows;
   }
   function size()
   {
      super.size();
      if(!this.isWordWrap())
      {
      }
      var _loc3_;
      if(this.getTextField() != null)
      {
         this.applyPropertiesToText(this.getTextField(),false);
         this.applyBoundsToText(this.getTextField(),this.getPaintBounds());
         _loc3_ = this.getTextField();
         if(this.isHtml())
         {
            _loc3_.styleSheet = this.getCSS();
            _loc3_.htmlText = this.text;
         }
         else
         {
            _loc3_.text = this.text;
         }
         _loc3_.background = false;
      }
   }
   function isAutoSize()
   {
      return this.columns == 0 || this.rows == 0;
   }
   function countPreferredSize()
   {
      var _loc2_;
      var _loc3_;
      var _loc4_;
      if(this.columns > 0 && this.rows > 0)
      {
         _loc3_ = this.getColumnWidth() * this.columns + this.getWidthMargin();
         _loc4_ = this.getRowHeight() * this.rows + this.getHeightMargin();
         _loc2_ = new org.aswing.geom.Dimension(_loc3_,_loc4_);
      }
      else if(this.rows <= 0 && this.columns <= 0)
      {
         _loc2_ = this.getTextFieldAutoSizedSize();
      }
      else if(this.rows > 0)
      {
         _loc2_ = this.getTextFieldAutoSizedSize();
         _loc2_.height = this.getRowHeight() * this.rows + this.getHeightMargin();
      }
      else
      {
         _loc2_ = this.getTextFieldAutoSizedSize();
      }
      return this.getInsets().getOutsideSize(_loc2_);
   }
   function getWordWrapWidth()
   {
      if(this.columns > 0)
      {
         return this.getColumnWidth() * this.columns + this.getWidthMargin();
      }
      return this.getPaintBounds().width;
   }
   function setMultiline(b)
   {
      if(this.multiline != b)
      {
         this.multiline = b;
         if(this.getTextField() != null)
         {
            this.getTextField().multiline = b;
         }
         else
         {
            this.repaint();
         }
         this.revalidate();
      }
   }
   function isMultiline()
   {
      return this.multiline;
   }
   function __onFocusGainedExtraFix()
   {
      if(org.aswing.FocusManager.getCurrentManager().receiveFocus(this.getInternalFocusObj()) != 0)
      {
         this.needResumeSelection = true;
      }
      else
      {
         this.needResumeSelection = false;
      }
   }
   function __uiTextSetFocus(oldFocus)
   {
      super.__uiTextSetFocus(oldFocus);
      if(this.needResumeSelection == true)
      {
         this.startWaitToResumeTheSelectionNextTime();
         this.needResumeSelection = false;
      }
   }
   function __uiTextChanged()
   {
      if(this.viewportSizeTesting)
      {
         return undefined;
      }
      super.__uiTextChanged();
      this.revalidate();
   }
   function __uiTextScrolled()
   {
      if(this.viewportSizeTesting)
      {
         return undefined;
      }
      var _loc4_ = this.getTextField();
      var _loc3_ = new org.aswing.geom.Point(_loc4_.hscroll,_loc4_.scroll - 1);
      var _loc5_ = Math.abs(this.viewPos.y - _loc3_.y) >= 1 || Math.abs(this.viewPos.x - _loc3_.x) >= 1;
      if(_loc5_)
      {
         this.viewPos.setLocation(_loc3_);
         this.fireStateChanged();
      }
      super.__uiTextScrolled();
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(ON_STATE_CHANGED,func,obj);
   }
   function getVerticalUnitIncrement()
   {
      if(this.verticalUnitIncrement == undefined)
      {
         return 1;
      }
      return this.verticalUnitIncrement;
   }
   function getVerticalBlockIncrement()
   {
      if(this.verticalBlockIncrement == undefined)
      {
         return 10;
      }
      return this.verticalBlockIncrement;
   }
   function getHorizontalUnitIncrement()
   {
      if(this.horizontalUnitIncrement == undefined)
      {
         return this.getColumnWidth();
      }
      return this.horizontalUnitIncrement;
   }
   function getHorizontalBlockIncrement()
   {
      if(this.horizontalBlockIncrement == undefined)
      {
         return this.getColumnWidth() * 10;
      }
      return this.horizontalBlockIncrement;
   }
   function setVerticalUnitIncrement(increment)
   {
      if(this.verticalUnitIncrement != increment)
      {
         this.verticalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setVerticalBlockIncrement(increment)
   {
      if(this.verticalBlockIncrement != increment)
      {
         this.verticalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalUnitIncrement(increment)
   {
      if(this.horizontalUnitIncrement != increment)
      {
         this.horizontalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalBlockIncrement(increment)
   {
      if(this.horizontalBlockIncrement != increment)
      {
         this.horizontalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setViewportTestSize(s)
   {
      this.viewportSizeTesting = true;
      this.setSize(s);
      this.validateScroll();
      this.viewportSizeTesting = false;
   }
   function getExtentSize()
   {
      var _loc2_ = this.getTextField();
      if(_loc2_ == null)
      {
         return new org.aswing.geom.Dimension(1,1);
      }
      var _loc4_;
      var _loc6_;
      _loc4_ = _loc2_._width;
      var _loc7_ = _loc2_.bottomScroll;
      var _loc5_ = _loc2_.scroll;
      var _loc3_ = _loc7_ - _loc5_ + 1;
      _loc6_ = _loc3_;
      return new org.aswing.geom.Dimension(_loc4_,_loc6_);
   }
   function getViewSize()
   {
      var _loc2_ = this.getTextField();
      if(_loc2_ == null)
      {
         return new org.aswing.geom.Dimension(0,0);
      }
      var _loc3_;
      var _loc10_;
      if(this.isWordWrap())
      {
         _loc3_ = _loc2_._width;
         _loc2_.hscroll = 0;
      }
      else if(_loc2_.textWidth + 5 > _loc2_._width)
      {
         _loc3_ = _loc2_._width + _loc2_.maxhscroll;
      }
      else
      {
         _loc3_ = _loc2_._width;
         _loc2_.hscroll = 0;
         _loc2_.background = false;
      }
      var _loc8_ = _loc2_.bottomScroll;
      var _loc7_ = _loc2_.maxscroll;
      var _loc6_ = _loc2_.scroll;
      var _loc4_ = _loc8_ - _loc6_ + 1;
      var _loc9_ = _loc7_ + _loc4_;
      var _loc5_ = 1;
      _loc10_ = _loc9_ - _loc5_;
      return new org.aswing.geom.Dimension(_loc3_,_loc10_);
   }
   function getViewPosition()
   {
      return new org.aswing.geom.Point(this.viewPos);
   }
   function setViewPosition(p)
   {
      this.restrictionViewPos(p);
      if(!this.viewPos.equals(p))
      {
         this.viewPos.setLocation(p);
         this.validateScroll();
         this.fireStateChanged();
      }
   }
   function validateScroll()
   {
      var _loc4_ = Math.round(this.viewPos.x);
      var _loc3_ = Math.round(this.viewPos.y) + 1;
      var _loc2_ = this.getTextField();
      if(_loc2_.hscroll != _loc4_)
      {
         _loc2_.hscroll = _loc4_;
      }
      if(_loc2_.scroll != _loc3_)
      {
         _loc2_.scroll = _loc3_;
      }
      _loc2_.background = false;
   }
   function getVisibleRows()
   {
      if(this.getTextField() != null)
      {
         return this.getExtentSize().height;
      }
      return Math.floor(this.getHeight() / this.getRowHeight());
   }
   function scrollRectToVisible(contentRect)
   {
      this.setViewPosition(new org.aswing.geom.Point(contentRect.x,contentRect.y));
   }
   function scrollToBottomLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,1.7976931348623157e+308));
   }
   function scrollToBottomRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,1.7976931348623157e+308));
   }
   function scrollToTopLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,0));
   }
   function scrollToTopRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,0));
   }
   function restrictionViewPos(p)
   {
      var _loc3_ = this.getViewMaxPos();
      p.x = Math.max(0,Math.min(_loc3_.x,p.x));
      p.y = Math.max(0,Math.min(_loc3_.y,p.y));
      return p;
   }
   function getViewMaxPos()
   {
      var _loc4_ = this.getExtentSize();
      var _loc3_ = this.getViewSize();
      var _loc2_ = new org.aswing.geom.Point(_loc3_.width - _loc4_.width,_loc3_.height - _loc4_.height);
      if(_loc2_.x < 0)
      {
         _loc2_.x = 0;
      }
      if(_loc2_.y < 0)
      {
         _loc2_.y = 0;
      }
      return _loc2_;
   }
   function getViewportPane()
   {
      return this;
   }
}
